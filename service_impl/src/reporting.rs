use crate::booking_information::period_overlaps_week;
use crate::gen_service_impl;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    sync::Arc,
};

use async_trait::async_trait;
use dao::rebooking_batch::RebookingBatchState;
use dao::TransactionDao;
use service::{
    absence::{AbsenceCategory, AbsencePeriod, AbsenceService, ResolvedAbsence},
    carryover::CarryoverService,
    clock::ClockService,
    employee_work_details::{EmployeeWorkDetails, EmployeeWorkDetailsService},
    extra_hours::{
        Availability, ExtraHours, ExtraHoursCategory, ExtraHoursService, ExtraHoursSource,
        ReportType,
    },
    permission::{Authentication, HR_PRIVILEGE},
    rebooking_batch::RebookingBatchService,
    reporting::{
        CustomExtraHours, EmployeeReport, ExtraHoursReportCategory, GroupedReportHours,
        ShortEmployeeReport, WorkingHoursDay,
    },
    sales_person::{SalesPerson, SalesPersonService},
    shiftplan_report::{ShiftplanReportDay, ShiftplanReportService},
    special_days::{SpecialDay, SpecialDayService, SpecialDayType},
    toggle::ToggleService,
    uuid_service::UuidService,
    PermissionService, ServiceError,
};
use shifty_utils::{DayOfWeek, ShiftyDate, ShiftyWeek};
use tokio::join;
use tracing::info;
use uuid::Uuid;

pub trait IteratorExt {
    fn collect_to_hash_map_by<K, F>(self, f: F) -> HashMap<K, Arc<[Self::Item]>>
    where
        Self: Iterator + Sized,
        K: Clone + Eq + std::hash::Hash,
        F: Fn(&Self::Item) -> K,
    {
        let vec_map = self.fold(HashMap::new(), |mut map, item| {
            let key = f(&item);
            map.entry(key.clone()).or_insert_with(Vec::new).push(item);
            map
        });
        let vec_map: HashMap<K, Arc<[Self::Item]>> = vec_map
            .into_iter()
            .map(|(key, vec)| (key, vec.into()))
            .collect();
        vec_map
    }
}
impl<T> IteratorExt for T where T: Iterator {}

#[test]
pub fn iterator_test() {
    let vec = [(1, 1), (2, 5), (1, 6)];
    let map = vec.iter().collect_to_hash_map_by(|e| e.0);
    assert_eq!(map.len(), 2);
    let first_sum = map.get(&1).unwrap().iter().map(|e| e.1).sum::<i32>();
    let second_sum = map.get(&2).unwrap().iter().map(|e| e.1).sum::<i32>();
    assert_eq!(first_sum, 7);
    assert_eq!(second_sum, 5);
}

gen_service_impl! {
    struct ReportingServiceImpl: ReportingService = ReportingServiceDeps {
        ExtraHoursService: ExtraHoursService<Transaction = Self::Transaction> = extra_hours_service,
        ShiftplanReportService: ShiftplanReportService<Transaction = Self::Transaction> = shiftplan_report_service,
        EmployeeWorkDetailsService: EmployeeWorkDetailsService<Transaction = Self::Transaction, Context = Self::Context> = employee_work_details_service,
        SalesPersonService: SalesPersonService<Transaction = Self::Transaction, Context = Self::Context> = sales_person_service,
        CarryoverService: CarryoverService<Transaction = Self::Transaction> = carryover_service,
        PermissionService: PermissionService<Context = Self::Context> = permission_service,
        ClockService: ClockService = clock_service,
        UuidService: UuidService = uuid_service,
        // Phase 8.4: Additiver Merge — AbsenceService-derived hours werden
        // unbedingt mit den lebenden extra_hours summiert (kein Feature-Flag-
        // Switch mehr; FeatureFlagService-Dep wurde hier entfernt — M-03).
        AbsenceService: AbsenceService<Context = Self::Context, Transaction = Self::Transaction> = absence_service,
        TransactionDao: TransactionDao<Transaction = Self::Transaction> = transaction_dao,
        // Phase 25: Holiday derive-on-read — SpecialDayService is Basic-tier
        // (no Transaction type), ToggleService is Basic-tier. ReportingService
        // is Business-Logic tier and may consume both — no cycle.
        SpecialDayService: SpecialDayService<Context = Self::Context> = special_day_service,
        ToggleService: ToggleService<Context = Self::Context, Transaction = Self::Transaction> = toggle_service,
        // Phase 55 (HR-ALERT-01/03, 55-03): Basic-Tier RebookingBatchService
        // fuer den has_pending_rebooking-Lookup im short-report. RebookingBatch
        // ist Basic (kennt keinen Domain-Service) → kein Zyklus mit der BL-
        // Reconciliation, die ihrerseits ReportingService konsumiert.
        RebookingBatchService: RebookingBatchService<Context = Self::Context, Transaction = Self::Transaction> = rebooking_batch_service,
    }
}

pub fn find_working_hours_for_calendar_week(
    working_hours: &[EmployeeWorkDetails],
    year: u32,
    week: u8,
) -> impl Iterator<Item = &EmployeeWorkDetails> {
    working_hours.iter().filter(move |wh| {
        (year, week) >= (wh.from_year, wh.from_calendar_week)
            && (year, week) <= (wh.to_year, wh.to_calendar_week)
    })
}

/// CVC-03 / D-OVERLAP-AGG = SUM: Aggregiert `committed_voluntary` über alle
/// in der ISO-Woche aktiven `EmployeeWorkDetails`-Rows per **SUM**.
///
/// Liegen zwei überlappende Rows in derselben Woche (Daten-Anomalie — Versionen
/// sind normalerweise sequenziell, aber `find_working_hours_for_calendar_week`
/// kann mehrere Rows liefern), wird deren `committed_voluntary` summiert —
/// konsistent mit dem `expected_hours`-Präzedenzfall in `reporting.rs` (`.fold`-
/// Pfad, gleiche Selektion). Das Boolean-`.any()`-Pattern des Cap-Flags
/// generalisiert nicht auf einen numerischen Wert und wird hier nicht kopiert.
///
/// **Ist-Zustand (gemessen in Phase 64, Plan 64-05).** Der in der frueheren
/// Fassung dieses Doc-Comments angekuendigte Read-Site („Phase 15
/// (Reporting-Integration) konsumiert diesen Helper direkt") ist **nie
/// entstanden**. Ein Grep ueber alle `*.rs` liefert ausschliesslich die Definition
/// hier und die vier Tests im Modul `test_committed_voluntary_for_calendar_week`
/// derselben Datei — kein Produktions-Aufrufer. Der Helper ist weiterhin inert.
///
/// Das Planungs-Soll (Phase 64, PSOLL-01) benutzt diesen Helper **nicht**, sondern
/// [`committed_voluntary_weight_for_week`]: dieser Helper summiert ohne
/// `relation`-Skalierung und wuerde in einer Randwoche die ganze Wochenzusage
/// melden, obwohl der Vertrag die Woche nur teilweise abdeckt [D-64-06].
pub fn committed_voluntary_for_calendar_week(
    working_hours: &[EmployeeWorkDetails],
    year: u32,
    week: u8,
) -> f32 {
    find_working_hours_for_calendar_week(working_hours, year, week)
        .map(|wh| wh.committed_voluntary)
        .sum()
}

/// Phase 54 (VOL-ACCT-01-Soll, D-F2-01):
/// Pro-rata-Verteilung von `committed_voluntary` fuer eine ISO-Woche.
/// Iteriert Mo..So, waehlt fuer jeden Tag die aktive `EmployeeWorkDetails`
/// via `find_working_hours_for_calendar_week` (fuer die ISO-Woche des Tages),
/// summiert (`committed_voluntary / 7.0`) je Tag.
///
/// Bei Mid-Week-Vertragswechsel (z.B. Mittwoch=>Donnerstag) ergibt das
/// 3/7*alt + 4/7*neu (siehe Test `f2_soll_prorata_midweek_change_d_f2_01`).
///
/// Guard: Existiert die ISO-Woche fuer das Jahr nicht (z.B. 53 in einem
/// 52-Wochen-Jahr), gibt die Funktion 0.0 zurueck.
///
/// Phase 54 Gap-Closure G1: bleibt als internal per-week Baustein
/// (weiterhin von Debug-Tests konsumiert; die Range-fn
/// `committed_voluntary_target_in_range` implementiert die tages-basierte
/// D-F2-01-Semantik direkt und nutzt diesen Helper nicht mehr).
///
/// Phase 64 (D-64-06): Das Planungs-Soll konsumiert diesen Helper **bewusst
/// nicht**. Seine 7-Tage-Basis ist eine Kalendertags-Skalierung, waehrend der
/// bezahlte Anteil des Planungs-Solls und die von ihm abgezogenen
/// Reduktionsterme werktags-basiert sind. Das Planungs-Soll benutzt
/// [`committed_voluntary_weight_for_week`].
pub fn committed_voluntary_prorata_for_week(
    working_hours: &[EmployeeWorkDetails],
    year: u32,
    week: u8,
) -> f32 {
    if week == 0 || week > time::util::weeks_in_year(year as i32) {
        return 0.0;
    }
    let Ok(monday) = time::Date::from_iso_week_date(year as i32, week, time::Weekday::Monday)
    else {
        return 0.0;
    };
    (0i64..7)
        .filter_map(|offset| {
            let day = monday + time::Duration::days(offset);
            // Aktiver Vertrag am Tag: matche EmployeeWorkDetails, deren
            // from_date..=to_date den Tag umschliesst (Mid-Week-Wechsel wird
            // so korrekt tagesgenau abgebildet).
            working_hours
                .iter()
                .filter(|wh| wh.deleted.is_none())
                .find(|wh| {
                    let from = match wh.from_date() {
                        Ok(d) => d.to_date(),
                        Err(_) => return false,
                    };
                    let to = match wh.to_date() {
                        Ok(d) => d.to_date(),
                        Err(_) => return false,
                    };
                    from <= day && day <= to
                })
                .map(|wh| wh.committed_voluntary / 7.0)
        })
        .sum()
}

// Phase 54 Gap-Closure 54-09-Ist-Fix: die frühere Range-basierte
// Voluntary-Ist-pure-fn (source=Manual-Filter über die ExtraHours-Rows)
// ist entfernt. Das Ist-Aggregat kommt jetzt aus dem bereits
// aggregierten `EmployeeReport::volunteer_hours` (via
// `ReportingService::get_report_for_employee_range`) — das deckt alle drei
// Erfassungsquellen (manuelle VolunteerWork-ExtraHours + Shiftplan-Cap-
// Überlauf + no_contract-Shiftplan-Stunden) konsistent ab, statt nur die
// erste zu zählen.
//
// Phase 57 (VOL-ACCT-04 / D-57-06): Der pauschale source-Marker-Filter aus
// Phase 55 (`source == ExtraHoursSource::Manual` am Eingang von
// `assemble_weeks`, `get_reports_for_all_employees`, `hours_per_week` und
// `overall_extra_work_hours`, D-55-A1) ist ENTFERNT. Er verwarf beide Beine
// des Rebooking-Pairs — auch das `+h`-ExtraWork-Bein, das die Balance anheben
// soll — und machte den Übertrag freiwillig→bezahlt damit wirkungslos.
// Zuständig für die Balance-Relevanz ist jetzt wieder ausschließlich die
// Kategorie-Semantik (`ExtraHoursCategory::as_report_type()` bzw.
// `::availability()`): `ExtraWork` zählt in Balance und Overall,
// `VolunteerWork` speist das Ehrenamt-Ist. Ein Pair über `h` hebt die Balance
// um `h` und senkt das Ehrenamt-Ist um `h`; das VOL-ACCT-01-Soll bleibt
// unberührt, weil es aus `committed_voluntary` stammt und keine ExtraHours
// liest (VOL-ACCT-03 Neufassung).
//
// `ExtraHoursSource` bleibt als reines Provenienz-Feld erhalten
// (UI-Kennzeichnung, spätere Undo-Fähigkeit) und wird für die Aggregation nur
// noch an EINER Stelle herangezogen: an der `extra_working_hours`-Summe in
// `assemble_weeks`, die über `availability()` statt über `as_report_type()`
// filtert. Dort wird gezielt die Kombination `VolunteerWork` UND `Rebooking`
// ausgenommen. Diese Einschränkung ist zwingend und gilt NICHT für
// gewöhnliche VolunteerWork-Rows: die zählen in der Wochenübersicht heute in
// overall/balance, im Jahresreport aber nicht (RISK-01) — eine vorbestehende
// Alt-Inkonsistenz, die Phase 57 bewusst weder behebt noch verschlimmert.

/// Phase 54 Gap-Closure G1 (VOL-STAT-01-Nenner, D-F1-01) +
/// Phase 54.5 (D-54.5-02): Anzahl ISO-Wochen im Range
/// `[from_date ..= to_date]`, in denen mindestens eine aktive
/// `EmployeeWorkDetails`-Row an mindestens einem Tag der Woche, der im
/// Range liegt, den Kalender-Wochen-Slot abdeckt. Eine Row mit
/// `expected_hours == 0` zaehlt MIT (D-F1-01).
///
/// **Absence-Overlay (D-54.5-02):** Eine ISO-Woche, in der mindestens ein
/// Absence-Tag desselben SalesPerson (kategorie-agnostisch — Vacation,
/// SickLeave, UnpaidLeave) mit Mo–So dieser Woche ueberlappt, zaehlt
/// **nicht** als Vertragswoche. Bewusster Ueberstich zu D-F1-01: 0-h-Vertraege
/// zaehlen weiterhin mit, aber Absence-Wochen fallen zusaetzlich raus, damit
/// der `ist_per_contract_week`-Nenner die tatsaechlich fuer Freiwilligenarbeit
/// verfuegbaren Wochen misst. Overlap-Test via [`period_overlaps_week`]
/// (Single Source of Truth, siehe `booking_information.rs`).
///
/// Edge-Weeks (Range startet oder endet mitten in einer ISO-Woche) zaehlen
/// als 1 Woche, sofern mindestens 1 Range-Tag durch aktiven Vertrag gedeckt
/// ist und keine Absence die Woche beruehrt — die tages-basierte Verduennung
/// findet in `committed_voluntary_target_in_range` (Zaehler) statt, nicht im
/// Wochen-Zaehler.
pub fn contract_weeks_count_in_range(
    working_hours: &[EmployeeWorkDetails],
    from_date: ShiftyDate,
    to_date: ShiftyDate,
    absences: &[AbsencePeriod],
) -> u32 {
    contract_weeks_in_range(working_hours, from_date, to_date, absences).len() as u32
}

/// Story 39: Die ISO-Wochen `(Jahr, KW)`, die
/// [`contract_weeks_count_in_range`] zaehlt. Der F1-Hybrid-Nenner braucht die
/// Identitaet der Wochen, weil `contract_weekly_hours == 0` eine
/// expected_hours=0-Vertragswoche nicht von einer vertraglosen Woche trennt.
pub fn contract_weeks_in_range(
    working_hours: &[EmployeeWorkDetails],
    from_date: ShiftyDate,
    to_date: ShiftyDate,
    absences: &[AbsencePeriod],
) -> BTreeSet<(u32, u8)> {
    let mut contract_weeks = BTreeSet::new();
    if from_date > to_date {
        return contract_weeks;
    }
    let from = from_date.to_date();
    let to = to_date.to_date();
    let mut day = from;
    while day <= to {
        // Bestimme ISO-Woche des aktuellen Tages und deren Mo/So.
        let (iso_year, iso_week, _) = day.to_iso_week_date();
        let monday = time::Date::from_iso_week_date(iso_year, iso_week, time::Weekday::Monday)
            .expect("valid ISO week");
        let sunday = time::Date::from_iso_week_date(iso_year, iso_week, time::Weekday::Sunday)
            .expect("valid ISO week");
        // Range-Overlap dieser Woche mit [from ..= to].
        let week_start = if monday > from { monday } else { from };
        let week_end = if sunday < to { sunday } else { to };
        // Pruefe, ob irgendein Tag in [week_start ..= week_end] durch aktiven
        // Vertrag gedeckt ist (D-F1-01: expected_hours=0 zaehlt MIT).
        let has_contract = (0i64..=((week_end - week_start).whole_days())).any(|off| {
            let d = week_start + time::Duration::days(off);
            working_hours.iter().any(|wh| {
                if wh.deleted.is_some() {
                    return false;
                }
                let from_d = match wh.from_date() {
                    Ok(x) => x.to_date(),
                    Err(_) => return false,
                };
                let to_d = match wh.to_date() {
                    Ok(x) => x.to_date(),
                    Err(_) => return false,
                };
                from_d <= d && d <= to_d
            })
        });
        // D-54.5-02: Absence-Overlay auf Mo..=So dieser ISO-Woche
        // (kategorie-agnostisch, deleted-Filter, `period_overlaps_week`
        // ist die Single Source of Truth in booking_information.rs).
        let has_absence = absences.iter().any(|p| {
            p.deleted.is_none() && period_overlaps_week(p.from_date, p.to_date, monday, sunday)
        });
        if has_contract && !has_absence {
            contract_weeks.insert((iso_year as u32, iso_week));
        }
        // Naechster Loop-Anker: sunday+1 (Anfang der Folgewoche), es sei denn
        // sunday >= to (dann sind wir fertig).
        if sunday >= to {
            break;
        }
        day = sunday + time::Duration::days(1);
    }
    contract_weeks
}

/// Phase 54 Gap-Closure G1 (VOL-ACCT-01-Soll, D-F2-01) +
/// Phase 54.5 (D-54.5-01, whole-week-out analog VFA-01 / D-26-03):
/// Summe der pro-rata-Beitraege im Range `[from_date ..= to_date]`. Fuer
/// jeden Tag im Range wird der aktive Vertrag (tages-basiert) gesucht;
/// summiert wird `committed_voluntary / 7.0` je Range-Tag mit aktivem
/// Vertrag. Edge-Weeks tragen so tages-genau bei (D-F2-01 Pro-Rata bleibt).
///
/// **Absence-Overlay (D-54.5-01):** Eine ISO-Woche mit mindestens einem
/// Absence-Tag desselben SalesPerson (kategorie-agnostisch — Vacation,
/// SickLeave, UnpaidLeave), dessen `[from_date, to_date]` mit Mo–So der
/// Woche ueberlappt, traegt **0** zum Soll bei (whole-week-out, nicht
/// pro-rata pro Tag). Die Semantik spiegelt Pfad A (Weekly-Anzeige,
/// `WeeklySummary.committed_voluntary_hours` in `booking_information.rs`)
/// und stellt die Ist/Soll-Symmetrie her — Ist ist in Absence-Wochen
/// faktisch 0, Soll ab v2.6.1 ebenfalls. Overlap-Test via
/// [`period_overlaps_week`] (Single Source of Truth).
pub fn committed_voluntary_target_in_range(
    working_hours: &[EmployeeWorkDetails],
    from_date: ShiftyDate,
    to_date: ShiftyDate,
    absences: &[AbsencePeriod],
) -> f32 {
    if from_date > to_date {
        return 0.0;
    }
    let from = from_date.to_date();
    let to = to_date.to_date();
    // D-54.5-01: Sammle die (iso_year, iso_week)-Paare der Wochen, in die
    // mindestens ein aktiver AbsencePeriod hineinragt. Der Set-Lookup im
    // Tages-Loop haelt die Komplexitaet linear in |range_days| + |absences|
    // statt |range_days| * |absences|.
    let mut absent_weeks: HashSet<(i32, u8)> = HashSet::new();
    if !absences.is_empty() {
        let mut day = from;
        while day <= to {
            let (iso_year, iso_week, _) = day.to_iso_week_date();
            let monday = time::Date::from_iso_week_date(iso_year, iso_week, time::Weekday::Monday)
                .expect("valid ISO week");
            let sunday = time::Date::from_iso_week_date(iso_year, iso_week, time::Weekday::Sunday)
                .expect("valid ISO week");
            let hit = absences.iter().any(|p| {
                p.deleted.is_none()
                    && period_overlaps_week(p.from_date, p.to_date, monday, sunday)
            });
            if hit {
                absent_weeks.insert((iso_year, iso_week));
            }
            if sunday >= to {
                break;
            }
            day = sunday + time::Duration::days(1);
        }
    }
    let mut total: f32 = 0.0;
    let mut day = from;
    while day <= to {
        // D-54.5-01: Wochen mit Absence tragen 0 bei (whole-week-out).
        let (iso_year, iso_week, _) = day.to_iso_week_date();
        if absent_weeks.contains(&(iso_year, iso_week)) {
            day += time::Duration::days(1);
            continue;
        }
        if let Some(wh) = active_work_details_for_day(working_hours, day) {
            total += wh.committed_voluntary / 7.0;
        }
        day += time::Duration::days(1);
    }
    total
}

/// Die an einem Kalendertag gueltige, nicht geloeschte
/// `EmployeeWorkDetails`-Zeile. Gemeinsames Tages-Praedikat von
/// [`committed_voluntary_target_in_range`] (Stundenkonto-Soll) und
/// [`committed_voluntary_plain_in_range`] (angezeigte Zusage) — beide muessen
/// denselben Vertrag sehen, sonst unterscheiden sich die Zahlen aus einem
/// anderen Grund als ihrer Absicht.
fn active_work_details_for_day(
    working_hours: &[EmployeeWorkDetails],
    day: time::Date,
) -> Option<&EmployeeWorkDetails> {
    working_hours.iter().find(|wh| {
        if wh.deleted.is_some() {
            return false;
        }
        let from_d = match wh.from_date() {
            Ok(x) => x.to_date(),
            Err(_) => return false,
        };
        let to_d = match wh.to_date() {
            Ok(x) => x.to_date(),
            Err(_) => return false,
        };
        from_d <= day && day <= to_d
    })
}

/// VOL-LIST-01 (User-Entscheid 2026-12-01): die **zugesagten** freiwilligen
/// Stunden im Range `[from_date ..= to_date]` — ohne jede Reduktion.
///
/// Unterschied zu [`committed_voluntary_target_in_range`]: dort wird das Soll
/// um Absence-Wochen gekuerzt (D-54.5-01, whole-week-out), damit Soll und Ist
/// in Urlaubswochen symmetrisch bei 0 liegen — das ist die richtige Groesse
/// fuer ein **Stundenkonto**. Die Freiwilligen-Uebersicht stellt dagegen
/// schlicht zwei Zahlen nebeneinander: was die Person zugesagt hat und was
/// eingetragen ist. Eine gekuerzte Zusage waere dort keine Antwort auf die
/// erste Frage. Die beiden Groessen existieren deshalb absichtlich parallel
/// und duerfen nicht zusammengefuehrt werden.
///
/// Tages-basiert pro-rata: je Range-Tag mit aktivem Vertrag
/// `committed_voluntary / 7.0`. Fuer eine ganze ISO-Woche (Mo..So) mit
/// durchgehend aktivem Vertrag ergibt das genau `committed_voluntary`;
/// Edge-Weeks tragen tages-genau bei.
pub fn committed_voluntary_plain_in_range(
    working_hours: &[EmployeeWorkDetails],
    from_date: ShiftyDate,
    to_date: ShiftyDate,
) -> f32 {
    if from_date > to_date {
        return 0.0;
    }
    let to = to_date.to_date();
    let mut total: f32 = 0.0;
    let mut day = from_date.to_date();
    while day <= to {
        if let Some(wh) = active_work_details_for_day(working_hours, day) {
            total += wh.committed_voluntary / 7.0;
        }
        day += time::Duration::days(1);
    }
    total
}

/// Caps shiftplan hours at expected hours when at least one of the active
/// `EmployeeWorkDetails` records for the week sets `cap_planned_hours_to_expected`.
/// Returns `(capped_shiftplan_hours, auto_volunteer_hours)`. When the cap is
/// inactive or would not bind, the shiftplan hours pass through unchanged and
/// `auto_volunteer_hours` is `0.0`. ExtraHours records are never affected by
/// this function.
pub fn apply_weekly_cap(
    cap_active: bool,
    shiftplan_hours: f32,
    expected_hours_for_week: f32,
) -> (f32, f32) {
    if cap_active && shiftplan_hours > expected_hours_for_week {
        (
            expected_hours_for_week,
            shiftplan_hours - expected_hours_for_week,
        )
    } else {
        (shiftplan_hours, 0.0)
    }
}

/// Phase 55 (HR-ALERT-01 / D-55-01): HR-Alert-Praedikat als testbare pure fn.
///
/// Der Banner/Alert fuer freiwillige Umbuchung feuert genau dann, wenn der
/// Mitarbeiter gedeckelt ist (`cap_active`), sein Stundenkonto mindestens
/// eine halbe Stunde im Minus liegt (`balance <= -0.5`) UND er ueberhaupt
/// freiwillige Ist-Stunden hat, die umgebucht werden koennen
/// (`voluntary_ist > 0.0`). Grenzfaelle: -0.49 → false, -0.5 → true,
/// -0.51 → true (siehe Truth-Table `alert_predicate_matrix`).
pub fn alert_predicate(balance: f32, voluntary_ist: f32, cap_active: bool) -> bool {
    cap_active && balance <= -0.5 && voluntary_ist > 0.0
}

/// Phase 55 (D-55-03): Vorgeschlagene Umbuchungs-Stunden als pure fn.
///
/// `min(|balance|, voluntary_ist)` — es kann hoechstens so viel umgebucht
/// werden, wie der Mitarbeiter im Minus liegt UND wie an freiwilligen
/// Ist-Stunden verfuegbar ist. Backend-computed (kein FE-Arithmetik-Vorgriff,
/// HR-ALERT-02).
pub fn proposed_hours(balance: f32, voluntary_ist: f32) -> f32 {
    balance.abs().min(voluntary_ist)
}

/// Phase 52 Follow-Up #2 (WOP-04): Priority function for the cross-category
/// absence resolver. Mirrors `service_impl::absence::absence_category_priority`
/// (D-Phase2-03, BUrlG §9). Kept crate-private so the assemble_weeks pure
/// helper reproduces the exact tie-breaker semantics of
/// `AbsenceService::derive_hours_for_range`.
fn absence_category_priority(category: &AbsenceCategory) -> u8 {
    match category {
        AbsenceCategory::SickLeave => 3,
        AbsenceCategory::Vacation => 2,
        AbsenceCategory::UnpaidLeave => 1,
    }
}

/// Phase 52 Follow-Up #2 (WOP-04): Pure, in-memory replacement for
/// `AbsenceService::derive_hours_for_range` restricted to a single ISO week.
///
/// **Byte-identical to** `derive_hours_for_range(monday, sunday, sales_person_id, ...)`
/// for the week `(year, week)` given the same inputs — same day iteration,
/// same active-contract selection, same dominant-category resolver, same
/// per-week workdays cap with fractional-day support.
///
/// Inputs (all pre-loaded once at the top of `assemble_weeks`, then reused):
/// - `absences_for_person`: slice of `AbsencePeriod` filtered to this person
///   (already `deleted IS NULL` from the DAO). Order must be `by from_date`
///   to match the DAO's `find_by_sales_person` ordering (irrelevant for
///   correctness because we use `max_by_key`, but preserved for parity).
/// - `contracts_for_person`: slice of `EmployeeWorkDetails` for this person.
/// - `holidays_this_week`: `BTreeSet<Date>` of holidays overlapping this week
///   (`SpecialDayType::Holiday`, `deleted IS NULL`). Used to skip holiday
///   days from absence computation.
fn derive_hours_for_week_pure(
    year: u32,
    week: u8,
    absences_for_person: &[&AbsencePeriod],
    contracts_for_person: &[EmployeeWorkDetails],
    holidays_this_week: &BTreeSet<time::Date>,
) -> BTreeMap<time::Date, ResolvedAbsence> {
    let mut result: BTreeMap<time::Date, ResolvedAbsence> = BTreeMap::new();
    // Build the seven days Monday..Sunday of the target ISO week.
    let Ok(monday) = time::Date::from_iso_week_date(year as i32, week, time::Weekday::Monday) else {
        return result;
    };
    let Ok(sunday) = time::Date::from_iso_week_date(year as i32, week, time::Weekday::Sunday) else {
        return result;
    };

    // Per-week workdays counter — starts at 0, capped at `workdays_per_week`.
    // Single-week scope, so we don't need a map keyed by Monday.
    let mut week_counted: f32 = 0.0;

    // Iterate Mon..=Sun via day-offset (0..7). Safe across month/year boundaries
    // because `time::Date + time::Duration::days(i64)` is total for values in
    // year range.
    for day_offset in 0i64..7 {
        let day = monday + time::Duration::days(day_offset);
        if day > sunday {
            break;
        }
        // Active contract for this day.
        let active_contract = contracts_for_person.iter().find(|wh| {
            if wh.deleted.is_some() {
                return false;
            }
            let from_date = match wh.from_date() {
                Ok(d) => d.to_date(),
                Err(_) => return false,
            };
            let to_date = match wh.to_date() {
                Ok(d) => d.to_date(),
                Err(_) => return false,
            };
            from_date <= day && day <= to_date
        });
        let Some(contract) = active_contract else {
            continue;
        };
        // Availability: only checked weekdays may bear absence.
        if !contract.has_day_of_week(day.weekday()) {
            continue;
        }
        if holidays_this_week.contains(&day) {
            continue;
        }

        // Dominant active absence for this day (priority ordering,
        // ties broken by `max_by_key` = last-encountered wins — preserved).
        let dominant = absences_for_person
            .iter()
            .filter(|ap| ap.deleted.is_none() && ap.from_date <= day && day <= ap.to_date)
            .max_by_key(|ap| absence_category_priority(&ap.category));
        let Some(dominant) = dominant else {
            continue;
        };

        let workdays = contract.workdays_per_week as f32;
        let hours_per_day = contract.hours_per_day();
        if workdays <= 0.0 || hours_per_day <= 0.0 {
            continue;
        }

        let remaining = workdays - week_counted;
        if remaining <= 0.0 {
            continue;
        }

        let day_fraction_factor: f32 = match dominant.day_fraction {
            service::absence::DayFraction::Half => 0.5,
            service::absence::DayFraction::Full => 1.0,
        };
        let counted = day_fraction_factor.min(remaining);
        week_counted += counted;
        result.insert(
            day,
            ResolvedAbsence {
                category: dominant.category,
                hours: counted * hours_per_day,
                days: counted,
            },
        );
    }

    result
}

/// Phase 52 Follow-Up #2 (WOP-04): Pure, in-memory replacement for
/// `build_derived_holiday_map` restricted to a single ISO week.
///
/// **Byte-identical to** the async `build_derived_holiday_map(monday, sunday, ...)`
/// call for the week `(year, week)` given the same inputs.
///
/// Inputs (pre-loaded once at the top of `assemble_weeks`):
/// - `cutoff`: pre-parsed `holiday_auto_credit` toggle value; `None` disables
///   the auto-credit (D-25-05).
/// - `special_days_this_week`: slice of `SpecialDay` rows overlapping this
///   week (filtered upstream).
/// - `working_hours`: contracts for this person.
/// - `extra_hours`: per-week extra hours (manual-wins gate).
fn build_derived_holiday_map_for_week_pure(
    year: u32,
    week: u8,
    cutoff: Option<time::Date>,
    special_days_this_week: &[SpecialDay],
    working_hours: &[EmployeeWorkDetails],
    extra_hours_for_person: &[ExtraHours],
) -> HashMap<time::Date, f32> {
    let mut result: HashMap<time::Date, f32> = HashMap::new();
    let Some(cutoff) = cutoff else {
        return result;
    };
    for sd in special_days_this_week.iter() {
        if sd.day_type != SpecialDayType::Holiday {
            continue;
        }
        let holiday_date = match time::Date::from_iso_week_date(
            sd.year as i32,
            sd.calendar_week,
            time::Weekday::from(sd.day_of_week),
        ) {
            Ok(d) => d,
            Err(_) => continue,
        };
        if holiday_date < cutoff {
            continue;
        }
        let has_manual = extra_hours_for_person.iter().any(|eh| {
            eh.category == ExtraHoursCategory::Holiday && eh.date_time.date() == holiday_date
        });
        if has_manual {
            continue;
        }
        if let Some(wh) = find_working_hours_for_calendar_week(working_hours, year, week).next() {
            if wh.has_day_of_week(time::Weekday::from(sd.day_of_week)) {
                let hours = wh.holiday_hours();
                if hours > 0.0 {
                    result.insert(holiday_date, hours);
                }
            }
        }
    }
    result
}

impl<Deps: ReportingServiceDeps> ReportingServiceImpl<Deps> {
    /// Phase 25 (HOL-01/02, HCFG-01/03): Build a per-employee derived-holiday map
    /// for a date range. The map is keyed by the concrete holiday date and
    /// contains the credited hours (= `EmployeeWorkDetails::holiday_hours()`).
    ///
    /// Returns an empty map when:
    /// - The `holiday_auto_credit` toggle has no `value` set (automation off, D-25-05).
    /// - A manual `ExtraHours(Holiday)` already covers the same employee+day
    ///   (manual wins, D-25-03 / HCFG-03).
    ///
    /// Respects year-boundary-safe ISO-week date arithmetic (uses
    /// `time::Date::from_iso_week_date`, never manual week math — Pitfall 1).
    async fn build_derived_holiday_map(
        &self,
        from_date: ShiftyDate,
        to_date: ShiftyDate,
        working_hours: &[EmployeeWorkDetails],
        extra_hours: &[ExtraHours],
        context: Authentication<Deps::Context>,
    ) -> Result<std::collections::HashMap<time::Date, f32>, ServiceError> {
        // Step 1: Read cutoff from toggle service (D-25-05).
        // Treat Unauthorized as "no cutoff configured" (automation off) rather than
        // propagating the error — the reporting service is called with various
        // authentication contexts (e.g. mock-auth tests) where the toggle service
        // requires a real user ID but the caller has none.
        let toggle_value = match self
            .toggle_service
            .get_toggle_value("holiday_auto_credit", context.clone(), None)
            .await
        {
            Ok(v) => v,
            Err(ServiceError::Unauthorized) => return Ok(std::collections::HashMap::new()),
            Err(e) => return Err(e),
        };
        let cutoff: time::Date = match toggle_value
            .as_deref()
            .and_then(|s| {
                time::Date::parse(s, &time::format_description::well_known::Iso8601::DEFAULT).ok()
            }) {
            Some(d) => d,
            None => return Ok(std::collections::HashMap::new()), // automation off
        };

        let mut result: std::collections::HashMap<time::Date, f32> =
            std::collections::HashMap::new();

        // Step 2: Iterate over every ISO week in the range, fetch special days.
        let from_week = from_date.as_shifty_week();
        let to_week = to_date.as_shifty_week();
        for week in from_week.iter_until(&to_week) {
            let special_days = self
                .special_day_service
                .get_by_week(week.year, week.week, context.clone())
                .await?;

            for sd in special_days.iter() {
                // Only process Holiday entries (not ShortDay etc.).
                if sd.day_type != service::special_days::SpecialDayType::Holiday {
                    continue;
                }

                // Step 3: Convert (year, calendar_week, day_of_week) → concrete date.
                // Use time::Date::from_iso_week_date to handle year-boundary correctly.
                let holiday_date = match time::Date::from_iso_week_date(
                    sd.year as i32,
                    sd.calendar_week,
                    time::Weekday::from(sd.day_of_week),
                ) {
                    Ok(d) => d,
                    Err(_) => continue, // invalid date — defensive skip
                };

                // Step 4: Cutoff gate (HCFG-01, D-25-05).
                if holiday_date < cutoff {
                    continue;
                }

                // Step 5: Conflict check — manual ExtraHours(Holiday) for same day
                // takes priority (D-25-03 / HCFG-03).
                let has_manual = extra_hours.iter().any(|eh| {
                    eh.category == ExtraHoursCategory::Holiday
                        && eh.date_time.date() == holiday_date
                });
                if has_manual {
                    continue; // manual wins — skip auto-credit for this day
                }

                // Step 6: Find contract valid this week. Credit only when the
                // employee's contract covers this day-of-week (D-25-02).
                if let Some(wh) =
                    find_working_hours_for_calendar_week(working_hours, week.year, week.week).next()
                {
                    if wh.has_day_of_week(time::Weekday::from(sd.day_of_week)) {
                        let hours = wh.holiday_hours();
                        if hours > 0.0 {
                            result.insert(holiday_date, hours);
                        }
                    }
                }
            }
        }

        Ok(result)
    }

    /// Phase 52 (WOP-02): Per-week aggregation helper — single source of truth
    /// for the `get_week` / `get_year` output semantics.
    ///
    /// Input contract:
    /// - `weeks`: list of `(year, iso_week)` tuples to aggregate over. Order is
    ///   preserved in the return value.
    /// - `work_details`, `shiftplan_reports`, `extra_hours`: three fully-loaded
    ///   slice references. The helper filters each slice per-week internally.
    ///   Callers own the bulk load (single-week callers may pass the week's own
    ///   query result; year-batch callers pass a year's worth in one shot).
    ///
    /// Per-week semantics (byte-identical to the pre-refactor `get_week` body,
    /// D-52-08/09):
    /// - `find_working_hours_for_calendar_week` selects contract rows.
    /// - `apply_weekly_cap` fires PER-WEEK against the raw shiftplan hours,
    ///   NEVER aggregated across the year (CVC-06).
    /// - `derive_hours_for_range` (async DAO, per-person per-week).
    /// - `build_derived_holiday_map` (async, per-person per-week).
    /// - `sales_person_service.get` + `is_paid` filter run per-person per-week
    ///   (R9 / D-06 / CVC-10). This is intentionally NOT hoisted out.
    /// - No `shortday_gate` toggle read — Chain-C gating remains in
    ///   `booking_information.get_weekly_summary` (D-52-09, R8).
    ///
    /// Phase 52 Follow-Up (WOP-04): callers pass two in-memory indexes to
    /// eliminate O(N_persons × N_weeks) per-iteration cost:
    /// - `sales_person_index`: `HashMap<Uuid, SalesPerson>` — replaces per-person
    ///   per-week `sales_person_service.get(sp_id, ...)` DAO roundtrip with an
    ///   O(1) lookup. Callers build it from `sales_person_service.get_all(...)`.
    /// - `working_hours_by_sp`: `HashMap<Uuid, Arc<[EmployeeWorkDetails]>>` —
    ///   pre-bucketed by sales_person_id ONCE before the week loop, so
    ///   `find_working_hours_for_calendar_week` runs against a small per-person
    ///   slice instead of re-bucketing every week. Callers build it once from
    ///   `work_details` before delegating.
    ///
    /// Both indexes are byte-identical to the pre-follow-up shape (same rows,
    /// same order per-person after the internal grouping). No new DAO calls.
    ///
    /// Phase 52 Follow-Up #2 (WOP-04): three additional year-scope caches are
    /// built ONCE at the top of the helper (before the week loop) and replace
    /// three per-(person × week) chains that dominated post-follow-up latency:
    /// - `holiday_auto_credit` toggle read → ONCE per `assemble_weeks` call
    ///   (was: 9 588 reads per year-request). `Unauthorized → None` preserved
    ///   (D-25-05).
    /// - `special_day_service.get_by_week` per unique (year, week) in `weeks`
    ///   (was: N_persons × N_weeks calls = 11 466 per year-request). Bulk load
    ///   is skipped entirely when there are no absences to filter AND the
    ///   auto-credit toggle is off — preserving test-mock ergonomics.
    /// - `absence_service.derive_hours_for_range` → in-memory computation from
    ///   caller-passed `all_absences` (was: N_persons × N_weeks async calls
    ///   = 4 746 per year-request). Semantics preserved via
    ///   `derive_hours_for_week_pure`. Permission semantics: `all_absences` is
    ///   loaded by the caller with `Authentication::Full` (mirrors the
    ///   pre-follow-up-1 `sales_person_service.get_all` pattern) — the outer
    ///   permission gate on `get_week`/`get_year` remains authoritative.
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn assemble_weeks(
        &self,
        weeks: &[(u32, u8)],
        work_details: &[EmployeeWorkDetails],
        shiftplan_reports: &[ShiftplanReportDay],
        extra_hours: &[ExtraHours],
        all_absences: &[AbsencePeriod],
        sales_person_index: &HashMap<Uuid, SalesPerson>,
        working_hours_by_sp: &HashMap<Uuid, Arc<[EmployeeWorkDetails]>>,
        context: Authentication<Deps::Context>,
        tx: Option<Deps::Transaction>,
    ) -> Result<Vec<(u8, Arc<[ShortEmployeeReport]>)>, ServiceError> {
        let _ = work_details; // Retained in signature for byte-identity of caller shape (Wave-2 contract).
        let _ = &tx; // tx is retained for signature compat; per-iteration DAO calls no longer use it.
        let mut assembled: Vec<(u8, Arc<[ShortEmployeeReport]>)> =
            Vec::with_capacity(weeks.len());

        // ─── Follow-Up #2: one-shot year-scope preloads ─────────────────────
        //
        // (a) `holiday_auto_credit` toggle → cutoff date. Read ONCE with the
        //     caller's `context`. Preserves the `Unauthorized → None` shape
        //     from the pre-follow-up per-call implementation (D-25-05).
        let toggle_value_res = self
            .toggle_service
            .get_toggle_value("holiday_auto_credit", context.clone(), None)
            .await;
        let cutoff: Option<time::Date> = match toggle_value_res {
            Ok(v) => v.as_deref().and_then(|s| {
                time::Date::parse(s, &time::format_description::well_known::Iso8601::DEFAULT).ok()
            }),
            Err(ServiceError::Unauthorized) => None,
            Err(e) => return Err(e),
        };

        // (b) Bucketing of `all_absences` by sales_person_id — pure in-memory.
        //     Only referenced from the pure derive helper; ordering preserved
        //     (find_all returns rows ordered by (sales_person_id, from_date),
        //     so per-person entries stay in from_date order).
        let mut absences_by_sp: HashMap<Uuid, Vec<&AbsencePeriod>> = HashMap::new();
        for ap in all_absences.iter() {
            if ap.deleted.is_some() {
                continue;
            }
            absences_by_sp.entry(ap.sales_person_id).or_default().push(ap);
        }
        let has_any_absences = !absences_by_sp.is_empty();

        // (c) Special-day preload per unique (year, week) — only when needed.
        //     Needed when either (i) the holiday-auto-credit toggle is on
        //     (`cutoff.is_some()`) so `build_derived_holiday_map_for_week_pure`
        //     has data, OR (ii) at least one absence exists so
        //     `derive_hours_for_week_pure` can skip holiday days.
        //     Otherwise skip the DAO calls entirely (byte-identical: both pure
        //     helpers return empty when their inputs are empty).
        let need_special_days = cutoff.is_some() || has_any_absences;
        let mut special_days_by_week: HashMap<(u32, u8), Arc<[SpecialDay]>> = HashMap::new();
        if need_special_days {
            let mut unique_weeks: HashSet<(u32, u8)> = HashSet::new();
            for &(y, w) in weeks {
                unique_weeks.insert((y, w));
            }
            for (y, w) in unique_weeks {
                let sds = self
                    .special_day_service
                    .get_by_week(y, w, context.clone())
                    .await?;
                special_days_by_week.insert((y, w), sds);
            }
        }

        // (d) Per-(year, week) holiday-date set for the absence-skip filter.
        //     Precomputed once to keep the per-person loop pure.
        let mut holidays_by_week: HashMap<(u32, u8), BTreeSet<time::Date>> = HashMap::new();
        if has_any_absences {
            for (&(y, w), sds) in special_days_by_week.iter() {
                let mut holidays: BTreeSet<time::Date> = BTreeSet::new();
                for sd in sds.iter() {
                    if sd.deleted.is_some() {
                        continue;
                    }
                    if sd.day_type != SpecialDayType::Holiday {
                        continue;
                    }
                    if let Ok(date) = time::Date::from_iso_week_date(
                        sd.year as i32,
                        sd.calendar_week,
                        sd.day_of_week.into(),
                    ) {
                        holidays.insert(date);
                    }
                }
                holidays_by_week.insert((y, w), holidays);
            }
        }

        let empty_special_days: Arc<[SpecialDay]> = Arc::from(Vec::<SpecialDay>::new());
        let empty_holidays: BTreeSet<time::Date> = BTreeSet::new();

        for &(year, week) in weeks {
            let shiftplan_report = shiftplan_reports
                .iter()
                .filter(|r| r.year == year && r.calendar_week == week)
                .collect_to_hash_map_by(|r| r.sales_person_id);
            let extra_hours_bucket = extra_hours
                .iter()
                .filter(|eh| {
                    let sw = eh.to_date().as_shifty_week();
                    sw.year == year && sw.week == week
                })
                .collect_to_hash_map_by(|eh| eh.sales_person_id);

            let mut result: Vec<ShortEmployeeReport> = Vec::new();

            for (sales_person_id, working_hours) in working_hours_by_sp.iter() {
                let sales_person_id = *sales_person_id;
                let working_hours: &[EmployeeWorkDetails] = working_hours.as_ref();
                let raw_shiftplan_hours = shiftplan_report
                    .get(&sales_person_id)
                    .map(|r| r.iter().map(|r| r.hours).sum::<f32>())
                    .unwrap_or(0.0);
                let employee_extra_hours = extra_hours_bucket.get(&sales_person_id);
                let extra_working_hours = employee_extra_hours
                    .map(|eh| {
                        eh.iter()
                            .filter(|eh| eh.category.availability() == Availability::Available)
                            // Phase 57 (VOL-ACCT-04 / D-57-06): Rebooking-
                            // getaggte VolunteerWork zaehlt NICHT in die
                            // Balance — das +h-ExtraWork-Bein desselben Pairs
                            // traegt die Anhebung bereits. Diese Summe filtert
                            // ueber availability(), nicht ueber
                            // as_report_type(), und VolunteerWork ist
                            // Available; ohne die Ausnahme wuerde das
                            // -h-Bein die Anhebung netto neutralisieren.
                            // Gewoehnliche (Nicht-Rebooking) VolunteerWork
                            // bleibt laut RISK-01 unveraendert Teil dieser
                            // Summe (vorbestehende Alt-Inkonsistenz zur
                            // Jahres-Sicht, nicht Scope dieser Phase).
                            .filter(|eh| {
                                !(eh.category == ExtraHoursCategory::VolunteerWork
                                    && eh.source == ExtraHoursSource::Rebooking)
                            })
                            .map(|eh| eh.amount)
                            .sum::<f32>()
                    })
                    .unwrap_or(0.0);
                let abense_hours = employee_extra_hours
                    .map(|eh| {
                        eh.iter()
                            .filter(|eh| eh.category.availability() == Availability::Unavailable)
                            .map(|eh| eh.amount)
                            .sum::<f32>()
                    })
                    .unwrap_or(0.0);
                let vacation_hours = employee_extra_hours
                    .map(|eh| {
                        eh.iter()
                            .filter(|eh| eh.category == ExtraHoursCategory::Vacation)
                            .map(|eh| eh.amount)
                            .sum::<f32>()
                    })
                    .unwrap_or(0.0);
                let sick_leave_hours = employee_extra_hours
                    .map(|eh| {
                        eh.iter()
                            .filter(|eh| eh.category == ExtraHoursCategory::SickLeave)
                            .map(|eh| eh.amount)
                            .sum::<f32>()
                    })
                    .unwrap_or(0.0);
                let holiday_hours = employee_extra_hours
                    .map(|eh| {
                        eh.iter()
                            .filter(|eh| eh.category == ExtraHoursCategory::Holiday)
                            .map(|eh| eh.amount)
                            .sum::<f32>()
                    })
                    .unwrap_or(0.0);
                let unavailable_hours = employee_extra_hours
                    .map(|eh| {
                        eh.iter()
                            .filter(|eh| eh.category == ExtraHoursCategory::Unavailable)
                            .map(|eh| eh.amount)
                            .sum::<f32>()
                    })
                    .unwrap_or(0.0);
                let unpaid_leave_hours = employee_extra_hours
                    .map(|eh| {
                        eh.iter()
                            .filter(|eh| eh.category == ExtraHoursCategory::UnpaidLeave)
                            .map(|eh| eh.amount)
                            .sum::<f32>()
                    })
                    .unwrap_or(0.0);
                let manual_volunteer_hours = employee_extra_hours
                    .map(|eh| {
                        eh.iter()
                            .filter(|eh| eh.category == ExtraHoursCategory::VolunteerWork)
                            .map(|eh| eh.amount)
                            .sum::<f32>()
                    })
                    .unwrap_or(0.0);
                let custom_absence_hours: Arc<[CustomExtraHours]> = {
                    let mut map: HashMap<(Uuid, Arc<str>), f32> = HashMap::new();
                    if let Some(eh_list) = employee_extra_hours {
                        for eh_entry in eh_list.iter() {
                            if let ExtraHoursCategory::CustomExtraHours(lazy_load_custom_def) =
                                &eh_entry.category
                            {
                                if let Some(custom_def) = lazy_load_custom_def.get() {
                                    let key = (custom_def.id, custom_def.name.clone());
                                    *map.entry(key).or_insert(0.0) += eh_entry.amount;
                                }
                            }
                        }
                    }
                    map.into_iter()
                        .map(|((id, name), hours)| CustomExtraHours { id, name, hours })
                        .collect::<Vec<_>>()
                        .into()
                };
                // See `get_week` for the has_contract_row / no-contract-volunteer
                // rationale (quick-260624-ujk). In the year-batch path the same
                // invariant holds: `all_for_year` returns only contract rows.
                let has_contract_row =
                    find_working_hours_for_calendar_week(working_hours, year, week)
                        .next()
                        .is_some();
                let (planned_hours, dynamic_hours): (f32, f32) =
                    find_working_hours_for_calendar_week(working_hours, year, week)
                        .map(|wh| weight_for_week(year, week, wh))
                        .map(|wfw| (wfw.0, wfw.1))
                        .fold((0.0, 0.0), |(acc_a, acc_b), (a, b)| (acc_a + a, acc_b + b));
                let cap_active = find_working_hours_for_calendar_week(working_hours, year, week)
                    .any(|wh| wh.cap_planned_hours_to_expected);
                // Gap 1 (Phase 8.4 / CR-01) + Gap 2 (WR-01): additiver
                // absence_period-Merge, derived VOR apply_weekly_cap.
                //
                // Phase 52 Follow-Up #2 (WOP-04): the per-(person, week) async
                // `derive_hours_for_range` DAO chain (absence_dao + work_details
                // + special_day_service) has been replaced with the pure
                // `derive_hours_for_week_pure` helper reading from the
                // year-scope preloads built at the top of `assemble_weeks`.
                // Byte-identical to the DAO path — the pure helper mirrors
                // `AbsenceServiceImpl::derive_hours_for_range` for a single
                // ISO week (same iteration, same active-contract selection,
                // same dominant-category resolver, same per-week workdays cap).
                let absences_for_person: Vec<&AbsencePeriod> = absences_by_sp
                    .get(&sales_person_id)
                    .cloned()
                    .unwrap_or_default();
                let holidays_this_week = holidays_by_week
                    .get(&(year, week))
                    .unwrap_or(&empty_holidays);
                let derived = derive_hours_for_week_pure(
                    year,
                    week,
                    &absences_for_person,
                    working_hours,
                    holidays_this_week,
                );
                let mut absence_derived_vacation_hours = 0.0_f32;
                let mut absence_derived_sick_leave_hours = 0.0_f32;
                let mut absence_derived_unpaid_leave_hours = 0.0_f32;
                for resolved in derived.values() {
                    match resolved.category {
                        AbsenceCategory::Vacation => {
                            absence_derived_vacation_hours += resolved.hours
                        }
                        AbsenceCategory::SickLeave => {
                            absence_derived_sick_leave_hours += resolved.hours
                        }
                        AbsenceCategory::UnpaidLeave => {
                            absence_derived_unpaid_leave_hours += resolved.hours
                        }
                    }
                }
                let abense_hours_for_balance = if !has_contract_row || planned_hours <= 0.0 {
                    0.0f32
                } else {
                    abense_hours
                };
                let absence_derived_balance_total = if !has_contract_row || planned_hours <= 0.0 {
                    0.0f32
                } else {
                    absence_derived_vacation_hours
                        + absence_derived_sick_leave_hours
                        + absence_derived_unpaid_leave_hours
                };
                // 4th injection point (Phase 34 / HSP-01/02, D-34-01).
                //
                // Phase 52 Follow-Up #2 (WOP-04): async
                // `build_derived_holiday_map` replaced with pure
                // `build_derived_holiday_map_for_week_pure`. Same inputs
                // (working_hours + per-week extra_hours), same cutoff (read
                // ONCE at the top of `assemble_weeks`), same special_day slice
                // (pre-loaded per unique (year, week)).
                let employee_extra_hours_owned: Vec<ExtraHours> = employee_extra_hours
                    .map(|arc| arc.iter().map(|r| (*r).clone()).collect())
                    .unwrap_or_default();
                let special_days_this_week = special_days_by_week
                    .get(&(year, week))
                    .unwrap_or(&empty_special_days);
                let derived_holiday_map = build_derived_holiday_map_for_week_pure(
                    year,
                    week,
                    cutoff,
                    special_days_this_week,
                    working_hours,
                    &employee_extra_hours_owned,
                );
                let derived_holiday_for_week: f32 = derived_holiday_map.values().sum();
                let holiday_derived_gated = if !has_contract_row || planned_hours <= 0.0 {
                    0.0f32
                } else {
                    derived_holiday_for_week
                };
                let holiday_hours = holiday_hours + holiday_derived_gated;
                // HSP-03 band guard / CR-01 — see `get_week` doc.
                let expected_hours_for_cap =
                    planned_hours - abense_hours_for_balance - absence_derived_balance_total;
                let (shiftplan_hours, auto_volunteer_hours) =
                    apply_weekly_cap(cap_active, raw_shiftplan_hours, expected_hours_for_cap);
                let expected_hours = expected_hours_for_cap - holiday_derived_gated;
                // Phase 64 (PSOLL-01..PSOLL-04) — Planungs-Soll, Konstruktionsstelle A.
                // Wortgleich zu Konstruktionsstelle B (`get_reports_for_all_employees`);
                // ein Seite-an-Seite-Diff zeigt nur die drei Reduktions-Quellausdruecke.
                //
                // **Diese Zahl ist eine ZUSAGE-Groesse, keine Bilanz-Groesse**
                // [D-64-05]. Ihr Zweck ist die Schichtplanung: die planende Person
                // muss sehen, was die jeweilige Person fuer die Woche zusagt — ob
                // diese Stunden bezahlt sind, ist dafuer unerheblich. Deshalb
                // fliesst die ehrenamtliche Zusage (`committed_voluntary`) ein. Die
                // Trennung von bezahltem Soll und Ehrenamt gilt fuer die BILANZ und
                // bleibt dort unberuehrt; fuer die PLANUNG gilt sie nicht. Wer die
                // Zusage hier wieder heraustrennt, „weil die Bilanz das auch so
                // macht", bricht den Zweck des Feldes.
                //
                // Der bezahlte Anteil wird an `dynamic_hours` gemessen, also an
                // Element 1 des `weight_for_week`-Rueckgabetupels — nie an Element 0
                // (`planned_hours`), das fuer dynamische Vertraege hart auf 0.0
                // gezwungen wird und die Reduktion genau dort ausfallen liesse, wo
                // sie gebraucht wird. Das ist die 64-01-Lehre, unveraendert.
                //
                // Das Gate haengt seit Plan 64-05 an `planning_base_for_target` und
                // nicht mehr an `dynamic_hours`: eine Person mit
                // `expected_hours == 0` und Zusage > 0 hat eine echte Zusage, und
                // das alte Gate lieferte fuer sie 0.0 — genau der in 64-04
                // gefundene Gap. Die Null-Basis-Garantie traegt es weiter: sind
                // Vertragsstunden UND Zusage 0 (oder `relation == 0.0`, Woche
                // ausserhalb der Vertragsgrenzen), ist die Basis exakt 0, das Gate
                // schaltet nicht, und das Planungs-Soll ist 0.0. Eine
                // Vertragszeile ohne gesetzten Wochentag ergibt `relation = NaN`
                // (vorbestehend); `NaN > 0.0` ist false, das Gate schaltet also
                // auch dort nicht.
                //
                // `target_reduction_scale` existiert, weil die Reduktionsterme aus
                // `expected_hours` abgeleitet sind (Stunden je Werktag) und eine
                // reine Subtraktion deshalb NUR den bezahlten Anteil kuerzen wuerde
                // [D-64-07]: 40h Vertrag + 10h Zusage, ein Abwesenheitstag von
                // fuenf ergaebe `50 - 8 = 42`, obwohl die Person nur 4/5 der Woche
                // da ist und 4/5 von 50 = 40 zusagt.
                //
                // Bei Zusage 0 folgt die PSOLL-04-Byte-Identitaet STRUKTURELL:
                // `committed_voluntary_for_target == 0` => `planning_base_for_target
                // == dynamic_hours` => `target_reduction_scale == 1.0` — und damit
                // steht Zeile fuer Zeile dieselbe Rechnung da, die 64-01 geschrieben
                // hat.
                //
                // KEIN `.max(0.0)` — der Bilanzpfad klemmt ebenfalls nicht. Das Gate
                // verhindert den STRUKTURELLEN Nullbasis-Fall, nicht Reduktionen
                // groesser als die Basis; ein Clamp bricht
                // `planning_target_not_clamped_when_reductions_exceed_base`.
                //
                // Die Zusage wird mit demselben `relation` skaliert wie der bezahlte
                // Anteil (werktags-basiert) [D-64-06]. Die tages-basierte
                // F2-Soll-Semantik (`committed_voluntary_target_in_range`,
                // whole-week-out) wird hier bewusst NICHT wiederverwendet: sie
                // loeschte die ganze Wochenzusage schon bei einem Abwesenheitstag,
                // waehrend D-64-05 proportional verlangt.
                let committed_voluntary_for_target: f32 =
                    find_working_hours_for_calendar_week(working_hours, year, week)
                        .map(|wh| committed_voluntary_weight_for_week(year, week, wh))
                        .sum();
                let planning_base_for_target = dynamic_hours + committed_voluntary_for_target;
                let target_reduction_scale = if dynamic_hours > 0.0 {
                    planning_base_for_target / dynamic_hours
                } else {
                    1.0f32
                };
                let reduce_target = has_contract_row && planning_base_for_target > 0.0;
                let absence_manual_for_target = abense_hours;
                let absence_derived_for_target = absence_derived_vacation_hours
                    + absence_derived_sick_leave_hours
                    + absence_derived_unpaid_leave_hours;
                let holiday_derived_for_target = derived_holiday_for_week;
                let planning_target_hours = if reduce_target {
                    planning_base_for_target
                        - (absence_manual_for_target
                            + absence_derived_for_target
                            + holiday_derived_for_target)
                            * target_reduction_scale
                } else {
                    0.0f32
                };
                let shiftplan_paid = if has_contract_row { shiftplan_hours } else { 0.0 };
                let no_contract_volunteer = if has_contract_row {
                    0.0
                } else {
                    shiftplan_hours
                };
                let volunteer_hours =
                    manual_volunteer_hours + auto_volunteer_hours + no_contract_volunteer;
                let dynamic_hours =
                    dynamic_hours - abense_hours_for_balance - absence_derived_balance_total;
                let overall_hours = shiftplan_paid + extra_working_hours;
                let balance_hours = overall_hours - expected_hours;
                // D-06 / CVC-10: is_paid-Filter — MUST stay per-person per-week
                // (R9 / T-52-03 mitigation).
                //
                // Phase 52 Follow-Up (WOP-04): resolve the sales person via the
                // caller-provided in-memory index (built once from
                // `sales_person_service.get_all(...)`) instead of a per-person
                // per-week DAO roundtrip. Fallback to the legacy `.get(...)` DAO
                // call preserves byte-identity when a sales_person_id shows up in
                // `working_hours_by_sp` but not in the index (should not happen
                // in practice — both feed from the same underlying tables — but
                // the fallback keeps the pre-follow-up error shape).
                let sales_person = match sales_person_index.get(&sales_person_id) {
                    Some(sp) => sp.clone(),
                    None => {
                        self.sales_person_service
                            .get(sales_person_id, Authentication::Full, tx.clone())
                            .await?
                    }
                };
                if !sales_person.is_paid.unwrap_or(false) {
                    continue;
                }
                result.push(ShortEmployeeReport {
                    sales_person: Arc::new(sales_person),
                    balance_hours,
                    dynamic_hours,
                    expected_hours,
                    overall_hours,
                    planning_target_hours,
                    vacation_hours: vacation_hours + absence_derived_vacation_hours,
                    sick_leave_hours: sick_leave_hours + absence_derived_sick_leave_hours,
                    holiday_hours,
                    unavailable_hours,
                    unpaid_leave_hours: unpaid_leave_hours + absence_derived_unpaid_leave_hours,
                    volunteer_hours,
                    custom_absence_hours,
                    // Phase 55 (55-03): der HR-Alert-Banner wird ueber den
                    // short-report `get_reports_for_all_employees` getrieben (die
                    // `/report`-Liste), nicht ueber diesen per-Woche-`assemble_weeks`/
                    // `get_week`-Pfad. Hier bleiben die Felder daher neutral
                    // (false/None); die Alert-Berechnung liegt ausschliesslich im
                    // Employee-Aggregat-Pfad (D-55-B Banner-Regel).
                    has_pending_rebooking: false,
                    pending_rebooking_id: None,
                });
            }

            assembled.push((week, result.into()));
        }

        Ok(assembled)
    }
}

#[async_trait]
impl<Deps: ReportingServiceDeps> service::reporting::ReportingService
    for ReportingServiceImpl<Deps>
{
    type Context = Deps::Context;
    type Transaction = Deps::Transaction;

    async fn get_reports_for_all_employees(
        &self,
        year: u32,
        until_week: u8,
        context: Authentication<Self::Context>,
        tx: Option<Self::Transaction>,
    ) -> Result<Arc<[ShortEmployeeReport]>, ServiceError> {
        let until_week = until_week.min(time::util::weeks_in_year(year as i32));

        self.permission_service
            .check_permission(HR_PRIVILEGE, context.clone())
            .await?;

        let working_hours = self
            .employee_work_details_service
            .all(Authentication::Full, tx.clone())
            .await?;

        let employees = self
            .sales_person_service
            .get_all(Authentication::Full, tx.clone())
            .await?;
        let mut short_employee_report: Vec<ShortEmployeeReport> = Vec::new();
        for paid_employee in employees
            .iter()
            .filter(|employee| employee.is_paid.unwrap_or(false))
        {
            let detailed_shiftplan_report = self
                .shiftplan_report_service
                .extract_shiftplan_report(
                    paid_employee.id,
                    ShiftyDate::first_day_in_year(year),
                    ShiftyWeek::new(year, until_week).as_date(DayOfWeek::Sunday),
                    Authentication::Full,
                    tx.clone(),
                )
                .await?;

            let working_hours: Arc<[EmployeeWorkDetails]> = working_hours
                .iter()
                .filter(|wh| wh.sales_person_id == paid_employee.id)
                .cloned()
                .collect();
            let extra_hours_array = self
                .extra_hours_service
                .find_by_sales_person_id_and_year(
                    paid_employee.id,
                    year,
                    until_week,
                    Authentication::Full,
                    tx.clone(),
                )
                .await?;
            let previous_year_carryover = self
                .carryover_service
                .get_carryover(
                    paid_employee.id,
                    year - 1,
                    Authentication::Full,
                    tx.clone(),
                )
                .await?
                .map(|c| c.carryover_hours)
                .unwrap_or(0.0);

            let additional_weeks = if until_week >= time::util::weeks_in_year(year as i32) {
                1
            } else {
                0
            };
            #[derive(Default)]
            struct WeeklyHours {
                shiftplan_hours: f32,
                extra_working_hours: f32,
                absense_hours: f32,
                planned_hours: f32,
                dynamic_hours: f32,
                vacation_hours: f32,
                sick_leave_hours: f32,
                holiday_hours: f32,
                unavailable_hours: f32,
                unpaid_leave_hours: f32,
                volunteer_hours: f32,
                custom_absence_hours: HashMap<(Uuid, Arc<str>), f32>,
                /// Per-Woche gegatete derived Balance-Reduktion (0.0 bei dynamischen Wochen).
                /// Gap (Phase 8.4 / CR-01): symmetrisch zu absense_hours (Z.263) und zur
                /// Referenz hours_per_week (Z.988). Verhindert dynamic-contract Balance-Asymmetrie (M-02).
                absence_derived_balance_hours: f32,
                /// Phase 64 (PSOLL-01..PSOLL-04): Planungs-Soll dieser Woche — die
                /// feiertags- und abwesenheitsreduzierte **Zusage** der Person
                /// [D-64-05]: bezahltes Wochen-Soll PLUS ehrenamtliche Zusage
                /// (`committed_voluntary`), auch fuer dynamische Vertraege und auch
                /// fuer 0h-Vertraege mit Zusage gefuellt. Wird pro Woche bereits
                /// NETTO gebildet (siehe Push-Stelle) und im fold nur addiert.
                planning_target_hours: f32,
                /// Phase 55 (HR-ALERT-01, 55-03): war die Person in mindestens
                /// einer Woche des Report-Fensters gedeckelt
                /// (`cap_planned_hours_to_expected`)? OR-reduziert im fold; Input
                /// fuer `alert_predicate` (Employee-Ebene). Default false.
                cap_active: bool,
            }

            // Gap (Phase 8.4 / CR-01): derived-Map VOR dem per-Woche-Fold berechnen, damit
            // jede Woche ihren gegateten Beitrag zur Balance-Reduktion bestimmen kann.
            // Range exakt auf das Report-Jahr begrenzt: [first_day_in_year(year) .. until_week-Sonntag].
            let derived = self
                .absence_service
                .derive_hours_for_range(
                    ShiftyDate::first_day_in_year(year).to_date(),
                    ShiftyWeek::new(year, until_week)
                        .as_date(DayOfWeek::Sunday)
                        .to_date(),
                    paid_employee.id,
                    context.clone(),
                    tx.clone(),
                )
                .await?;

            // Phase 25: Pre-compute per-employee derived-holiday map for the year range.
            // Empty when toggle has no value (automation off, D-25-05).
            let derived_holiday = self
                .build_derived_holiday_map(
                    ShiftyDate::first_day_in_year(year),
                    ShiftyWeek::new(year, until_week).as_date(DayOfWeek::Sunday),
                    &working_hours,
                    &extra_hours_array,
                    context.clone(),
                )
                .await?;

            let weekly_hours = (0..=until_week + additional_weeks)
                .map(|week| {
                    let target_year = year;
                    let year = if week == 0 {
                        year - 1
                    } else if week > time::util::weeks_in_year(year as i32) {
                        year + 1
                    } else {
                        year
                    };
                    let week = if week == 0 {
                        time::util::weeks_in_year(year as i32)
                    } else if week > time::util::weeks_in_year(year as i32) {
                        week - time::util::weeks_in_year(year as i32)
                    } else {
                        week
                    };

                    // User-Regel (quick-260624-ujk): Eine KW OHNE EmployeeWorkDetails-Zeile bedeutet,
                    // dass der Mitarbeiter in dieser Woche KEINEN Vertrag hat. Geleistete Shiftplan-Stunden
                    // sind dann Ehrenamt (volunteer), kein bezahltes Soll=Ist. Das unterscheidet sich vom
                    // dynamischen Vertrag (Zeile vorhanden, expected=0): dort gilt weiterhin Soll=Ist.
                    //
                    // Abgrenzung booking_information-Band-Logik: Die booking_information-Baender
                    // (committed_voluntary Band 1, volunteer_surplus Band 2) sind auf is_paid=false
                    // (unbezahlte Freiwillige) gegated. Dieser Pfad betrifft bezahlte Mitarbeiter
                    // ohne Vertragszeile. Beide Pfade sind disjunkt — keine Doppelzaehlung.
                    let has_contract_row =
                        find_working_hours_for_calendar_week(&working_hours, year, week)
                            .next()
                            .is_some();
                    let (expected_hours, dynamic_hours, committed_voluntary_for_target) =
                        find_working_hours_for_calendar_week(&working_hours, year, week)
                            .map(|wh| {
                                // Plan 64-05 (PSOLL-03): der auf das Zieljahr
                                // geklammerte Row wird EINMAL gebunden und von
                                // `weight_for_week` UND
                                // `committed_voluntary_weight_for_week` gelesen —
                                // sonst driften die Jahresgrenzen-Wochen zwischen
                                // bezahltem Anteil und Zusage auseinander. Die
                                // Klammer-Ausdruecke sind byte-identisch zu vorher,
                                // nur verschoben.
                                let clamped_work_details = wh.with_to_date(
                                    wh.to_date()
                                        .unwrap_or(ShiftyDate::last_day_in_year(target_year))
                                        .min(ShiftyDate::last_day_in_year(target_year))
                                    ).with_from_date(
                                        wh.from_date()
                                            .unwrap_or(ShiftyDate::first_day_in_year(target_year))
                                            .max(ShiftyDate::first_day_in_year(target_year))
                                    );
                                let (expected_hours, dynamic_hours, _, _) =
                                    weight_for_week(year, week, &clamped_work_details);
                                let committed_voluntary = committed_voluntary_weight_for_week(
                                    year,
                                    week,
                                    &clamped_work_details,
                                );
                                (expected_hours, dynamic_hours, committed_voluntary)
                            })
                            .fold((0.0, 0.0, 0.0), |(acc_a, acc_b, acc_c), (a, b, c)| {
                                (acc_a + a, acc_b + b, acc_c + c)
                            });
                    // If expected hours is 0 or less, the planned hours and the working hours are the same
                    // because the balance should never be affected in this case.
                    let raw_shiftplan_hours: f32 = detailed_shiftplan_report
                        .iter()
                        .filter(|shift_plan_item| {
                            shift_plan_item.year == year && shift_plan_item.calendar_week == week && shift_plan_item.to_date().map(|d| d.to_date().year() as u32).ok() == Some(target_year)
                        })
                        .map(|shift_plan_item| shift_plan_item.hours)
                        .sum();
                    let cap_active = find_working_hours_for_calendar_week(&working_hours, year, week)
                        .any(|wh| wh.cap_planned_hours_to_expected);
                    let (shiftplan_hours, auto_volunteer_hours) =
                        apply_weekly_cap(cap_active, raw_shiftplan_hours, expected_hours);
                    // Per-Woche gegatete derived Balance-Reduktion (Referenz: hours_per_week Z.988-996).
                    // Bei dynamischen Wochen (expected_hours <= 0.0) ist der Beitrag 0.0 —
                    // symmetrisch zu absense_hours (Z.263 weiter unten).
                    let absence_derived_balance_hours = if expected_hours <= 0.0 {
                        0.0f32
                    } else {
                        derived
                            .iter()
                            .filter(|(d, _)| {
                                let w = ShiftyDate::from(**d).as_shifty_week();
                                w.year == year && w.week == week
                            })
                            .map(|(_, r)| r.hours)
                            .sum::<f32>()
                    };
                    // Phase 57 (WR-01): manuelle VolunteerWork-Rows der Woche. Die
                    // beiden Sonderzweige unten setzten `volunteer_hours` bis
                    // Phase 57 aus reinen Shiftplan-Groessen und zaehlten diese
                    // Rows UEBERHAUPT NICHT — anders als der Normal-Zweig
                    // (Z. 1486-1491), `hours_per_week` und `assemble_weeks`
                    // (Z. 962-969). Fuer ein Rebooking-Paar hiess das im
                    // no-contract-Zweig: das `+h`-ExtraWork-Bein hebt die Balance,
                    // das `-h`-VolunteerWork-Bein verpufft — dieselben Stunden
                    // zaehlten doppelt.
                    let manual_volunteer_hours: f32 = extra_hours_array
                        .iter()
                        .filter(|extra_hours| {
                            extra_hours.category == ExtraHoursCategory::VolunteerWork
                                && extra_hours.date_time.iso_week() == week
                                && extra_hours.date_time.year() as u32 == year
                        })
                        .map(|extra_hours| extra_hours.amount)
                        .sum();
                    // Phase 64 (PSOLL-01..PSOLL-04) — Planungs-Soll, Konstruktionsstelle B.
                    //
                    // Die Bausteine werden VOR der Dreiwege-Verzweigung berechnet:
                    // der dynamische Zweig kennt die Feiertags-/Abwesenheits-
                    // Groessen heute ueberhaupt nicht — sie existieren nur im
                    // Normal-Zweig. Die gefilterte Wochen-Liste bekommt einen
                    // EIGENEN Namen und ersetzt die gleichnamige Variable im
                    // Normal-Zweig NICHT: die kleine Doppelberechnung haelt die
                    // bestehenden Bilanzpfade Zeile fuer Zeile unveraendert.
                    let week_extra_hours_for_target: Vec<_> = extra_hours_array
                        .iter()
                        .filter(|eh| {
                            eh.date_time.iso_week() == week
                                && eh.date_time.year() as u32 == year
                        })
                        .collect();
                    let absence_manual_for_target = week_extra_hours_for_target
                        .iter()
                        .filter(|eh| eh.category.as_report_type() == ReportType::AbsenceHours)
                        .map(|eh| eh.amount)
                        .sum::<f32>();
                    let holiday_derived_for_target: f32 = derived_holiday
                        .iter()
                        .filter(|(date, _)| {
                            let w = ShiftyDate::from(**date).as_shifty_week();
                            w.year == year && w.week == week
                        })
                        .map(|(_, h)| h)
                        .sum();
                    let absence_derived_for_target: f32 = derived
                        .iter()
                        .filter(|(d, _)| {
                            let w = ShiftyDate::from(**d).as_shifty_week();
                            w.year == year && w.week == week
                        })
                        .map(|(_, r)| r.hours)
                        .sum();
                    // **Diese Zahl ist eine ZUSAGE-Groesse, keine Bilanz-Groesse**
                    // [D-64-05]. Ihr Zweck ist die Schichtplanung: die planende
                    // Person muss sehen, was die jeweilige Person fuer die Woche
                    // zusagt — ob diese Stunden bezahlt sind, ist dafuer
                    // unerheblich. Die Trennung von bezahltem Soll und Ehrenamt
                    // gilt fuer die BILANZ und bleibt dort unberuehrt; fuer die
                    // PLANUNG gilt sie nicht. Wer die Zusage hier wieder
                    // heraustrennt, „weil die Bilanz das auch so macht", bricht den
                    // Zweck des Feldes.
                    //
                    // Der bezahlte Anteil wird an `dynamic_hours` gemessen, also an
                    // Element 1 des `weight_for_week`-Tupels — NICHT an
                    // `expected_hours`, das hier Element 0 ist und fuer jede Woche
                    // eines dynamischen Vertrags 0; die Reduktion fiele dann genau
                    // dort aus, wo sie gebraucht wird.
                    //
                    // Das Gate haengt seit Plan 64-05 an `planning_base_for_target`
                    // und nicht mehr an `dynamic_hours`: eine Person mit
                    // `expected_hours == 0` und Zusage > 0 hat eine echte Zusage,
                    // und das alte Gate lieferte fuer sie 0.0.
                    //
                    // `target_reduction_scale` [D-64-07], die strukturelle
                    // PSOLL-04-Byte-Identitaet bei Zusage 0, das fehlende
                    // `.max(0.0)` und die `relation`-Skalierung [D-64-06]: die
                    // ausfuehrliche Begruendung steht wortgleich an
                    // Konstruktionsstelle A (`assemble_weeks`).
                    let planning_base_for_target = dynamic_hours + committed_voluntary_for_target;
                    let target_reduction_scale = if dynamic_hours > 0.0 {
                        planning_base_for_target / dynamic_hours
                    } else {
                        1.0f32
                    };
                    let reduce_target = has_contract_row && planning_base_for_target > 0.0;
                    let planning_target_hours_for_week = if reduce_target {
                        planning_base_for_target
                            - (absence_manual_for_target
                                + absence_derived_for_target
                                + holiday_derived_for_target)
                                * target_reduction_scale
                    } else {
                        0.0f32
                    };
                    if !has_contract_row {
                        // Ehrenamt-Pfad (quick-260624-ujk): Keine Vertragszeile fuer diese KW.
                        // Shiftplan-Stunden fliessen als Ehrenamt, NICHT in overall/planned.
                        // ExtraWork bleibt in extra_working_hours (explizit erfasste bezahlte Leistung).
                        let extra_work: f32 = extra_hours_array
                            .iter()
                            .filter(|extra_hours| {
                                extra_hours.category == ExtraHoursCategory::ExtraWork
                                &&
                                extra_hours.date_time.iso_week() == week
                                    && extra_hours.date_time.year() as u32 == year
                            })
                            .map(|extra_hours| extra_hours.amount)
                            .sum();
                        WeeklyHours {
                            shiftplan_hours: 0.0,
                            extra_working_hours: extra_work,
                            absense_hours: 0.0,
                            planned_hours: 0.0,
                            dynamic_hours,
                            vacation_hours: 0.0,
                            sick_leave_hours: 0.0,
                            holiday_hours: 0.0,
                            unavailable_hours: 0.0,
                            unpaid_leave_hours: 0.0,
                            volunteer_hours: manual_volunteer_hours
                                + auto_volunteer_hours
                                + shiftplan_hours,
                            custom_absence_hours: HashMap::new(),
                            absence_derived_balance_hours: 0.0,
                            planning_target_hours: planning_target_hours_for_week,
                            cap_active,
                        }
                    } else if expected_hours <= 0.0 {
                        // Dynamischer Vertrag (Zeile vorhanden, expected=0): Soll=Ist.
                        let extra_work: f32 = extra_hours_array
                            .iter()
                            .filter(|extra_hours| {
                                extra_hours.category == ExtraHoursCategory::ExtraWork
                                &&
                                extra_hours.date_time.iso_week() == week
                                    && extra_hours.date_time.year() as u32 == year
                            })
                            .map(|extra_hours| extra_hours.amount)
                            .sum();
                        // Phase 57 (CR-03, hier fuer den Summary-Pfad nachgezogen):
                        // Rebooking-getaggte ExtraWork-Rows werden aus dem SOLL
                        // dieses Soll=Ist-Zweigs herausgerechnet — sonst hebt das
                        // `+h`-Bein zugleich `overall` und `planned` (Balance
                        // neutral), waehrend das `-h`-Bein `volunteer_hours` sehr
                        // wohl senkt: `h` Stunden wuerden verschwinden. Identisch
                        // zu `hours_per_week` (Z. 2344-2352).
                        let rebooked_extra_work: f32 = extra_hours_array
                            .iter()
                            .filter(|extra_hours| {
                                extra_hours.source == ExtraHoursSource::Rebooking
                                    && extra_hours.category == ExtraHoursCategory::ExtraWork
                                    && extra_hours.date_time.iso_week() == week
                                    && extra_hours.date_time.year() as u32 == year
                            })
                            .map(|extra_hours| extra_hours.amount)
                            .sum();
                        let overall_hours = extra_work + shiftplan_hours;
                        WeeklyHours {
                            shiftplan_hours,
                            extra_working_hours: extra_work,
                            absense_hours: 0.0,
                            planned_hours: overall_hours - rebooked_extra_work,
                            dynamic_hours,
                            vacation_hours: 0.0,
                            sick_leave_hours: 0.0,
                            holiday_hours: 0.0,
                            unavailable_hours: 0.0,
                            unpaid_leave_hours: 0.0,
                            volunteer_hours: manual_volunteer_hours + auto_volunteer_hours,
                            custom_absence_hours: HashMap::new(),
                            absence_derived_balance_hours: 0.0,
                            planning_target_hours: planning_target_hours_for_week,
                            cap_active,
                        }
                    } else {
                        let week_extra_hours: Vec<_> = extra_hours_array
                            .iter()
                            .filter(|eh| eh.date_time.iso_week() == week
                                && eh.date_time.year() as u32 == year)
                            .collect();
                        let extra_working_hours = week_extra_hours
                            .iter()
                            .filter(|eh| eh.category.as_report_type() == ReportType::WorkingHours)
                            .map(|eh| eh.amount)
                            .sum::<f32>();
                        let absense_hours = week_extra_hours
                            .iter()
                            .filter(|eh| eh.category.as_report_type() == ReportType::AbsenceHours)
                            .map(|eh| eh.amount)
                            .sum::<f32>();
                        let vacation_hours = week_extra_hours
                            .iter()
                            .filter(|eh| eh.category == ExtraHoursCategory::Vacation)
                            .map(|eh| eh.amount)
                            .sum::<f32>();
                        let sick_leave_hours = week_extra_hours
                            .iter()
                            .filter(|eh| eh.category == ExtraHoursCategory::SickLeave)
                            .map(|eh| eh.amount)
                            .sum::<f32>();
                        let manual_holiday_hours = week_extra_hours
                            .iter()
                            .filter(|eh| eh.category == ExtraHoursCategory::Holiday)
                            .map(|eh| eh.amount)
                            .sum::<f32>();
                        // Phase 25 (injection point 1b): derived holiday for this (year, week).
                        // Must also be added to absense_hours (Pitfall 3 — Holiday is AbsenceHours).
                        let derived_holiday_for_week: f32 = derived_holiday
                            .iter()
                            .filter(|(date, _)| {
                                let w = ShiftyDate::from(**date).as_shifty_week();
                                w.year == year && w.week == week
                            })
                            .map(|(_, h)| h)
                            .sum();
                        let holiday_hours = manual_holiday_hours + derived_holiday_for_week;
                        let absense_hours = absense_hours + derived_holiday_for_week;
                        let unavailable_hours = week_extra_hours
                            .iter()
                            .filter(|eh| eh.category == ExtraHoursCategory::Unavailable)
                            .map(|eh| eh.amount)
                            .sum::<f32>();
                        let mut custom_absence_hours: HashMap<(Uuid, Arc<str>), f32> = HashMap::new();
                        for eh_entry in week_extra_hours.iter() {
                            if let ExtraHoursCategory::CustomExtraHours(lazy_load_custom_def) =
                                &eh_entry.category
                            {
                                if let Some(custom_def) = lazy_load_custom_def.get() {
                                    let key = (custom_def.id, custom_def.name.clone());
                                    *custom_absence_hours.entry(key).or_insert(0.0) += eh_entry.amount;
                                }
                            }
                        }
                        let unpaid_leave_hours = week_extra_hours
                            .iter()
                            .filter(|eh| eh.category == ExtraHoursCategory::UnpaidLeave)
                            .map(|eh| eh.amount)
                            .sum::<f32>();
                        let volunteer_hours = week_extra_hours
                            .iter()
                            .filter(|eh| eh.category == ExtraHoursCategory::VolunteerWork)
                            .map(|eh| eh.amount)
                            .sum::<f32>()
                            + auto_volunteer_hours;
                        WeeklyHours {
                            shiftplan_hours,
                            extra_working_hours,
                            absense_hours,
                            planned_hours: expected_hours,
                            dynamic_hours,
                            vacation_hours,
                            sick_leave_hours,
                            holiday_hours,
                            unavailable_hours,
                            unpaid_leave_hours,
                            volunteer_hours,
                            custom_absence_hours,
                            absence_derived_balance_hours,
                            planning_target_hours: planning_target_hours_for_week,
                            cap_active,
                        }
                    }
                })
                .fold(
                    WeeklyHours::default(),
                    |mut acc, week| {
                        acc.shiftplan_hours += week.shiftplan_hours;
                        acc.extra_working_hours += week.extra_working_hours;
                        acc.absense_hours += week.absense_hours;
                        acc.planned_hours += week.planned_hours;
                        acc.dynamic_hours += week.dynamic_hours;
                        acc.vacation_hours += week.vacation_hours;
                        acc.sick_leave_hours += week.sick_leave_hours;
                        acc.holiday_hours += week.holiday_hours;
                        acc.unavailable_hours += week.unavailable_hours;
                        acc.unpaid_leave_hours += week.unpaid_leave_hours;
                        acc.volunteer_hours += week.volunteer_hours;
                        acc.absence_derived_balance_hours += week.absence_derived_balance_hours;
                        acc.planning_target_hours += week.planning_target_hours;
                        // Phase 55 (HR-ALERT-01): cap_active auf Employee-Ebene
                        // OR-reduzieren (gedeckelt in irgendeiner Woche → true).
                        acc.cap_active = acc.cap_active || week.cap_active;
                        for ((id, name), hours) in week.custom_absence_hours {
                            *acc.custom_absence_hours.entry((id, name)).or_insert(0.0) += hours;
                        }
                        acc
                    },
                );
            let custom_absence_hours: Arc<[CustomExtraHours]> = weekly_hours.custom_absence_hours
                .into_iter()
                .map(|((id, name), hours)| CustomExtraHours { id, name, hours })
                .collect::<Vec<_>>()
                .into();
            // Ungegate Display-Jahreslumpen (fuer vacation_hours/sick_leave_hours/unpaid_leave_hours).
            // DISPLAY bleibt additiv und UNGEGATED — die derived Stunden erscheinen in den Display-Spalten
            // unabhaengig vom Vertragstyp (Truth 3 & 4, test_all_employees_additive_merge=12h).
            let mut absence_derived_vacation_hours = 0.0_f32;
            let mut absence_derived_sick_leave_hours = 0.0_f32;
            let mut absence_derived_unpaid_leave_hours = 0.0_f32;
            for resolved in derived.values() {
                match resolved.category {
                    AbsenceCategory::Vacation => absence_derived_vacation_hours += resolved.hours,
                    AbsenceCategory::SickLeave => absence_derived_sick_leave_hours += resolved.hours,
                    AbsenceCategory::UnpaidLeave => absence_derived_unpaid_leave_hours += resolved.hours,
                }
            }
            // Gap (Phase 8.4 / CR-01): per-Woche-gegatete Balance-Reduktion. Display bleibt ungegate
            // (Jahreslumpen absence_derived_vacation/sick/unpaid), aber die expected/balance-Reduktion
            // zaehlt nur die derived Stunden der Wochen MIT Vertragsarbeitszeit — symmetrisch zu
            // absense_hours (dynamic-Zweig Z.263) und zur Referenz hours_per_week (Z.988).
            // Verhindert dynamic-contract Balance-Asymmetrie (M-02).
            let expected_hours = weekly_hours.planned_hours - weekly_hours.absense_hours - weekly_hours.absence_derived_balance_hours;
            let dynamic_hours = weekly_hours.dynamic_hours - weekly_hours.absense_hours - weekly_hours.absence_derived_balance_hours;
            let overall_hours = weekly_hours.shiftplan_hours + weekly_hours.extra_working_hours;
            let balance_hours = overall_hours - expected_hours + previous_year_carryover;

            // Phase 55 (HR-ALERT-01/03, 55-03): F5-Modell-B-Banner-Regel
            // (D-55-B + D-55-07). Der Alert-Flag feuert nur, wenn das Praedikat
            // erfuellt ist UND kein entschiedener (approved|rejected) Batch im
            // Slot (sp, aktuelle iso_woche = until_week) liegt. Der Lookup
            // laeuft ausschliesslich fuer Alert-Kandidaten (Performance).
            let (has_pending_rebooking, pending_rebooking_id) = if alert_predicate(
                balance_hours,
                weekly_hours.volunteer_hours,
                weekly_hours.cap_active,
            ) {
                // Existiert ein ENTSCHIEDENER Batch im Slot? → Alert erloescht
                // (nach Approve UND Reject, D-55-07).
                let decided = self
                    .rebooking_batch_service
                    .find_by_sales_person_year_week(
                        paid_employee.id,
                        year,
                        until_week,
                        Authentication::Full,
                        tx.clone(),
                    )
                    .await?
                    .map(|batch| {
                        matches!(
                            batch.state,
                            RebookingBatchState::Approved | RebookingBatchState::Rejected
                        )
                    })
                    .unwrap_or(false);
                if decided {
                    (false, None)
                } else {
                    // Banner zeigt sich. pending_rebooking_id = Some(id) falls ein
                    // offener pending-Batch existiert (HR muss ihn noch
                    // entscheiden), sonst None (HR loest den Suggest/Claim erst
                    // per Klick aus).
                    let pending_id = self
                        .rebooking_batch_service
                        .find_pending_for_sales_person(
                            paid_employee.id,
                            year,
                            until_week,
                            Authentication::Full,
                            tx.clone(),
                        )
                        .await?
                        .map(|batch| batch.id);
                    (true, pending_id)
                }
            } else {
                (false, None)
            };

            short_employee_report.push(ShortEmployeeReport {
                sales_person: Arc::new(paid_employee.clone()),
                balance_hours,
                dynamic_hours,
                expected_hours,
                overall_hours,
                // Phase 64 (PSOLL-01..PSOLL-04): KEINE weitere Subtraktion hier —
                // anders als `expected_hours` und `dynamic_hours` zwei Zeilen
                // weiter oben, die am Ende noch die akkumulierten
                // Abwesenheitsgroessen abziehen. Grund: genau diese akkumulierten
                // Groessen (`weekly_hours.absense_hours`,
                // `weekly_hours.absence_derived_balance_hours`) sind fuer
                // dynamische Wochen bewusst 0, die Endsubtraktion waere dort also
                // wirkungslos. Das Planungs-Soll wird deshalb bereits pro Woche
                // NETTO gebildet und hier nur durchgereicht.
                //
                // Plan 64-05: das gilt auch fuer die ehrenamtliche Zusage. Sie ist
                // pro Woche bereits in `planning_target_hours_for_week` enthalten
                // und dort proportional reduziert [D-64-05, D-64-07] — hier wird
                // NICHTS nachgerechnet.
                planning_target_hours: weekly_hours.planning_target_hours,
                vacation_hours: weekly_hours.vacation_hours + absence_derived_vacation_hours,
                sick_leave_hours: weekly_hours.sick_leave_hours + absence_derived_sick_leave_hours,
                holiday_hours: weekly_hours.holiday_hours,
                unavailable_hours: weekly_hours.unavailable_hours,
                unpaid_leave_hours: weekly_hours.unpaid_leave_hours + absence_derived_unpaid_leave_hours,
                volunteer_hours: weekly_hours.volunteer_hours,
                custom_absence_hours,
                has_pending_rebooking,
                pending_rebooking_id,
            });
        }
        Ok(short_employee_report.into())
    }

    async fn get_report_for_employee(
        &self,
        sales_person_id: &Uuid,
        year: u32,
        until_week: u8,
        context: Authentication<Self::Context>,
        tx: Option<Self::Transaction>,
    ) -> Result<EmployeeReport, ServiceError> {
        let first_day_of_year =
            ShiftyDate::first_day_in_year(year);
        let until_week = until_week.min(time::util::weeks_in_year(year as i32));
        let to_date = if until_week == time::util::weeks_in_year(year as i32) {
            ShiftyDate::last_day_in_year(year)
        } else {
            ShiftyDate::new(year, until_week, DayOfWeek::Sunday)?
        };

        self.get_report_for_employee_range(
            sales_person_id,
            first_day_of_year,
            to_date.min(ShiftyDate::last_day_in_year(year)),
            true,
            context,
            tx,
        )
        .await
    }

    async fn get_report_for_employee_range(
        &self,
        sales_person_id: &Uuid,
        from_date: ShiftyDate,
        to_date: ShiftyDate,
        include_carryover: bool,
        context: Authentication<Self::Context>,
        tx: Option<Self::Transaction>,
    ) -> Result<EmployeeReport, ServiceError> {
        let (hr_permission, user_permission) = join!(
            self.permission_service
                .check_permission(HR_PRIVILEGE, context.clone()),
            self.sales_person_service.verify_user_is_sales_person(
                *sales_person_id,
                context.clone(),
                tx.clone()
            ),
        );
        hr_permission.or(user_permission)?;

        let sales_person = self
            .sales_person_service
            .get(*sales_person_id, context.clone(), tx.clone())
            .await?;
        let working_hours = self
            .employee_work_details_service
            .find_by_sales_person_id(*sales_person_id, Authentication::Full, tx.clone())
            .await?;
        let shiftplan_report = self
            .shiftplan_report_service
            .extract_shiftplan_report(
                *sales_person_id,
                from_date,
                to_date,
                Authentication::Full,
                tx.clone(),
            )
            .await?;
        let extra_hours = self
            .extra_hours_service
            .find_by_sales_person_id_and_year_range(
                *sales_person_id,
                from_date,
                to_date,
                Authentication::Full,
                tx.clone(),
            )
            .await?;

        // Additiver Merge (Phase 8.4 / D-01): immer beide Quellen.
        // Die lebenden `extra_hours` fliessen ungefiltert (deleted IS NULL-
        // Filterung passiert bereits im DAO — D-02). Konvertierte extra_hours
        // sind via soft_delete_bulk (Phase 8.2) soft-deleted und fallen aus
        // dem DAO-Load bereits heraus (keine Doppelzaehlung per-row).
        let derived = self
            .absence_service
            .derive_hours_for_range(
                from_date.to_date(),
                to_date.to_date(),
                *sales_person_id,
                context.clone(),
                tx.clone(),
            )
            .await?;
        // D-18-04: year-lump absence_derived_*_hours removed — since Task 1 (UV-05) the
        // per-week GroupedReportHours already includes derived category hours, so the
        // top-level fields are sourced from by_week (single source of truth). The old
        // year-lump fold (absence_derived_vacation_hours etc.) is no longer needed here.

        // Phase 25: Precompute per-employee derived-holiday map for the range.
        // Returns empty map when toggle has no value (automation off, D-25-05).
        let derived_holiday = self
            .build_derived_holiday_map(
                from_date,
                to_date,
                &working_hours,
                &extra_hours,
                context.clone(),
            )
            .await?;

        // Hinweis: Das rohe, ungedeckelte shiftplan_hours wird bewusst NICHT mehr
        // fuer overall/balance/shiftplan_hours verwendet (Debug
        // `report-ehrenamt-gesamtstunden`). Der per-Woche gedeckelte Wert
        // `shiftplan_hours_by_week` (siehe unten) ist die einzige Quelle.
        let overall_extra_work_hours = extra_hours
            .iter()
            .filter(|eh| {
                eh.to_date() >= from_date
                    && eh.to_date() <= to_date
                    && eh.category.as_report_type() == ReportType::WorkingHours
            })
            .map(|eh| eh.amount)
            .sum::<f32>();
        let by_week = hours_per_week(
            &shiftplan_report,
            &extra_hours,
            &working_hours,
            &derived,
            &derived_holiday,
            from_date,
            to_date,
            sales_person.is_paid.unwrap_or(false),
        )?;
        let shiftplan_hours_by_week = by_week.iter().map(|week| week.shiftplan_hours).sum::<f32>();
        tracing::info!("Shiftplan hours: {}", shiftplan_hours_by_week);
        let (vacation_days, sick_leave_days, holiday_days, absence_days) = by_week.iter().fold(
            (0.0, 0.0, 0.0, 0.0),
            |(vacation_days, sick_leave_days, holiday_days, absence_days), week| {
                (
                    vacation_days + week.vacation_days(),
                    sick_leave_days + week.sick_leave_days(),
                    holiday_days + week.holiday_days(),
                    absence_days + week.absence_days(),
                )
            },
        );

        let planned_hours: f32 = by_week.iter().map(|week| week.expected_hours).sum();
        let dynamic_hours: f32 = by_week.iter().map(|week| week.dynamic_hours).sum();
        let vacation_entitlement = working_hours
            .iter()
            .map(|wh| wh.vacation_days_for_year(from_date.year()))
            .sum::<f32>()
            .round();
        let (previous_year_carryover, previous_year_vacation) = if include_carryover { self
            .carryover_service
            .get_carryover(
                *sales_person_id,
                from_date.year() - 1,
                Authentication::Full,
                tx.clone(),
            )
            .await?
            .map(|c| (c.carryover_hours, c.vacation))
            .unwrap_or((0.0, 0))
        } else {
            (0.0, 0)
        };

        let aggregated_custom_extra_hours: Arc<[CustomExtraHours]> = {
            let mut map: HashMap<(Uuid, Arc<str>), f32> = HashMap::new();
            for week_report in by_week.iter() {
                for custom_hour_entry in week_report.custom_extra_hours.iter() {
                    *map.entry((custom_hour_entry.id, custom_hour_entry.name.clone()))
                        .or_insert(0.0) += custom_hour_entry.hours;
                }
            }
            map.into_iter()
                .map(|((id, name), hours)| CustomExtraHours { id, name, hours })
                .collect::<Vec<_>>()
                .into()
        };

        // Debug `report-ehrenamt-gesamtstunden` / Phase-15 D-01: overall_hours,
        // balance_hours und shiftplan_hours muessen den per-Woche GEDECKELTEN
        // Wert (`shiftplan_hours_by_week`, via apply_weekly_cap) verwenden — NICHT
        // das rohe ungedeckelte `shiftplan_hours` (Z.577). Sonst leakt der
        // Cap-Ueberlauf (= auto_volunteer / Ehrenamt-Anteil) in die Gesamtstunden.
        // Der Ueberlauf zaehlt korrekt in volunteer_hours (by_week). Konsistent mit
        // get_reports_for_all_employees, das ebenfalls den gedeckelten Wert nutzt.
        let employee_report = EmployeeReport {
            sales_person: Arc::new(sales_person),
            balance_hours: shiftplan_hours_by_week + overall_extra_work_hours - planned_hours
                + previous_year_carryover,
            overall_hours: shiftplan_hours_by_week + overall_extra_work_hours,
            expected_hours: planned_hours,
            dynamic_hours,
            shiftplan_hours: shiftplan_hours_by_week,
            holiday_days,
            vacation_carryover: previous_year_vacation,
            vacation_days,
            vacation_entitlement: vacation_entitlement + previous_year_vacation as f32,
            sick_leave_days,
            absence_days,
            extra_work_hours: extra_hours
                .iter()
                .filter(|extra_hours| extra_hours.category == ExtraHoursCategory::ExtraWork)
                .map(|extra_hours| extra_hours.amount)
                .sum(),
            // UV-05 / D-18-04: by_week is the SINGLE SOURCE OF TRUTH for category hours.
            // Per-week fields already include extra_hours + derived (Task 1 / hours_per_week).
            // Summing by_week eliminates the old year-lump double-count while keeping the
            // correct additive total (extra_hours-for-week + derived-for-week per week).
            vacation_hours: by_week.iter().map(|w| w.vacation_hours).sum::<f32>(),
            sick_leave_hours: by_week.iter().map(|w| w.sick_leave_hours).sum::<f32>(),
            // Phase 25 (injection point 1c): switch to by_week single source of truth
            // (Option A from RESEARCH). by_week.holiday_hours already includes both
            // manual extra_hours + derived holiday hours (from hours_per_week 1a).
            // The billing-period snapshot reads EmployeeReport.holiday_hours — this
            // is why point 1c matters for HSNAP-01 correctness.
            holiday_hours: by_week.iter().map(|w| w.holiday_hours).sum::<f32>(),
            volunteer_hours: by_week.iter().map(|w| w.volunteer_hours).sum::<f32>(),
            unpaid_leave_hours: by_week.iter().map(|w| w.unpaid_leave_hours).sum::<f32>(),
            carryover_hours: previous_year_carryover,
            by_week,
            by_month: Arc::new([]),
            custom_extra_hours: aggregated_custom_extra_hours,
        };

        Ok(employee_report)
    }

    async fn get_week(
        &self,
        year: u32,
        week: u8,
        context: Authentication<Self::Context>,
        tx: Option<Self::Transaction>,
    ) -> Result<Arc<[ShortEmployeeReport]>, ServiceError> {
        // Phase 52 (WOP-02): thin wrapper. All aggregation semantics live in
        // `assemble_weeks` (single source of truth shared with `get_year` in
        // Wave 4). We load the same three inputs as before, then delegate on a
        // 1-element `weeks` slice. Byte-identity is structural — no code path
        // change.
        //
        // Note: pre-refactor `get_week` did NOT run its own transaction envelope
        // (no `use_transaction` / `commit`) — it forwarded whatever `tx` the
        // caller passed to each DAO call and returned. We preserve that exact
        // shape here so mock-based unit tests (which do not stub `commit`) stay
        // byte-identical.
        //
        // Auth check is done by working_hours_service.
        let work_details = self
            .employee_work_details_service
            .all_for_week(week, year, context.clone(), tx.clone())
            .await?;
        let shiftplan_report = self
            .shiftplan_report_service
            .extract_shiftplan_report_for_week(year, week, Authentication::Full, tx.clone())
            .await?;
        let extra_hours = self
            .extra_hours_service
            .find_by_week(year, week, Authentication::Full, tx.clone())
            .await?;
        info!("Extra hours: {:?}", &extra_hours);

        // Phase 52 Follow-Up (WOP-04): pre-build the two in-memory indexes
        // (sales_person load-once + working_hours bucketed by sp_id) before
        // delegating. Single-week callers pay a small O(N_sp + N_wd) upfront
        // cost but save the per-person DAO roundtrip inside `assemble_weeks`.
        let all_sales_persons = self
            .sales_person_service
            .get_all(Authentication::Full, tx.clone())
            .await?;
        let sales_person_index: HashMap<Uuid, SalesPerson> = all_sales_persons
            .iter()
            .map(|sp| (sp.id, sp.clone()))
            .collect();
        let working_hours_by_sp: HashMap<Uuid, Arc<[EmployeeWorkDetails]>> = work_details
            .iter()
            .cloned()
            .collect_to_hash_map_by(|wh| wh.sales_person_id);
        // Phase 52 Follow-Up #2 (WOP-04): bulk-load all absences ONCE, then
        // pass through to `assemble_weeks` which computes per-person per-week
        // absence hours in-memory (was: N_persons × N_weeks async DAO chains).
        // `Authentication::Full` mirrors the load-once pattern already used
        // for `sales_person_service.get_all(...)` above; the outer permission
        // gate on the REST/service caller remains authoritative.
        let all_absences = self
            .absence_service
            .find_all(Authentication::Full, tx.clone())
            .await?;

        let mut assembled = self
            .assemble_weeks(
                &[(year, week)],
                &work_details,
                &shiftplan_report,
                &extra_hours,
                &all_absences,
                &sales_person_index,
                &working_hours_by_sp,
                context,
                tx,
            )
            .await?;

        Ok(assembled
            .pop()
            .map(|(_, reports)| reports)
            .unwrap_or_else(|| Arc::from(Vec::<ShortEmployeeReport>::new())))
    }

    async fn get_year(
        &self,
        year: u32,
        context: Authentication<Self::Context>,
        tx: Option<Self::Transaction>,
    ) -> Result<Arc<[(u8, Arc<[ShortEmployeeReport]>)]>, ServiceError> {
        // Phase 52 (WOP-02): Batch-Variante von `get_week`. Drei Bulk-Load-
        // Roundtrips für das ganze Jahr statt 55×3, dann Delegation auf den
        // gemeinsamen `assemble_weeks`-Helper mit einem Vec über alle
        // ISO-Wochen des Jahres. Byte-Identität zu 55×`get_week` ist strukturell
        // garantiert (D-52-08 / D-52-09) — beide Pfade rufen denselben Helper mit
        // denselben Slice-Referenzen pro Woche auf.
        //
        // Wie `get_week` läuft dieser Pfad OHNE eigenen Transaction-Envelope
        // (kein `use_transaction`/`commit`): der Consumer entscheidet über
        // die TX-Lebenszeit; `tx.clone()` wird an die drei Bulk-Loads und an
        // `assemble_weeks` durchgereicht.
        let work_details = self
            .employee_work_details_service
            .all(Authentication::Full, tx.clone())
            .await?;
        // Follow-up #3: ISO-Wochenjahr-Batches (nicht Kalender-Jahr).
        // `assemble_weeks` bucketet Rows per ISO-Wochenjahr; die alten
        // `_for_year`/`find_by_year`-Methoden filterten kalendarisch und
        // verschluckten Rows an KW 1 / KW 53. Siehe SUMMARY der Follow-up-3.
        let shiftplan_reports = self
            .shiftplan_report_service
            .extract_shiftplan_report_for_iso_year(year, Authentication::Full, tx.clone())
            .await?;
        let extra_hours = self
            .extra_hours_service
            .find_by_iso_year(year, Authentication::Full, tx.clone())
            .await?;
        info!("Extra hours (year batch): {:?}", &extra_hours);

        // Phase 52 Follow-Up (WOP-04): pre-build the two in-memory indexes
        // ONCE, before iterating ~55 ISO weeks. This eliminates:
        //   1. `sales_person_service.get(sp_id, ...)` per (person × week) —
        //      replaced by `HashMap<Uuid, SalesPerson>` O(1) lookup.
        //   2. `collect_to_hash_map_by` on `work_details` per week + linear
        //      `find_working_hours_for_calendar_week` full-scans per (person,
        //      week) — replaced by pre-bucketed `HashMap<Uuid, Arc<[EmployeeWorkDetails]>>`.
        // Both indexes are pure in-memory rearrangements of data already loaded
        // by the bulk-load preamble above — no new DAO calls, byte-identical.
        let all_sales_persons = self
            .sales_person_service
            .get_all(Authentication::Full, tx.clone())
            .await?;
        let sales_person_index: HashMap<Uuid, SalesPerson> = all_sales_persons
            .iter()
            .map(|sp| (sp.id, sp.clone()))
            .collect();
        let working_hours_by_sp: HashMap<Uuid, Arc<[EmployeeWorkDetails]>> = work_details
            .iter()
            .cloned()
            .collect_to_hash_map_by(|wh| wh.sales_person_id);
        // Phase 52 Follow-Up #2 (WOP-04): year-batch absence bulk load. One
        // DAO roundtrip replaces N_persons × N_weeks per-(person, week)
        // `derive_hours_for_range` chains (~4 700 SQLite queries per request
        // pre-optimisation).
        let all_absences = self
            .absence_service
            .find_all(Authentication::Full, tx.clone())
            .await?;

        let weeks_in_year = time::util::weeks_in_year(year as i32);
        let weeks: Vec<(u32, u8)> = (1..=weeks_in_year).map(|w| (year, w)).collect();

        let assembled = self
            .assemble_weeks(
                &weeks,
                &work_details,
                &shiftplan_reports,
                &extra_hours,
                &all_absences,
                &sales_person_index,
                &working_hours_by_sp,
                context,
                tx,
            )
            .await?;

        Ok(assembled.into())
    }

    async fn get_employee_weekly_statistics(
        &self,
        sales_person_id: &Uuid,
        context: Authentication<Self::Context>,
        tx: Option<Self::Transaction>,
    ) -> Result<service::reporting::EmployeeWeeklyStatistics, ServiceError> {
        // STAT-01 / D-22-05: HR gate is the FIRST statement — no data fetched before auth.
        self.permission_service
            .check_permission(HR_PRIVILEGE, context.clone())
            .await?;

        // D-22-01: current year up to current ISO week.
        let today = self.clock_service.date_now();
        let (year, current_week, _) = today.to_iso_week_date();
        let year = year as u32;

        // D-22-06: reuse existing per-week data from get_report_for_employee.
        let report = self
            .get_report_for_employee(
                sales_person_id,
                year,
                current_week,
                context.clone(),
                tx,
            )
            .await?;

        // A-22-1 pure formula.
        let stats = service::reporting::average_worked_hours_per_week(&report.by_week);
        Ok(stats)
    }

    async fn get_employee_attendance_statistics(
        &self,
        sales_person_id: &Uuid,
        year: u32,
        until_week: u8,
        context: Authentication<Self::Context>,
        tx: Option<Self::Transaction>,
    ) -> Result<Option<service::reporting::EmployeeAttendanceStatistics>, ServiceError> {
        // D-AVG-05: HR gate is the FIRST await — no data fetched before auth.
        self.permission_service
            .check_permission(HR_PRIVILEGE, context.clone())
            .await?;

        // v2.2 post-ship RPT-02-Fix: is_dynamic-Filter entfernt. Die Wochentag-
        // Anwesenheits-Verteilung wird für ALLE Mitarbeiter berechnet — auch
        // für non-flexible Rollen ist die pro-Wochentag-Verteilung sinnvoll
        // (zeigt die tatsächliche Belegung im Zeitraum, unabhängig vom Contract).

        // D-AVG-04: aggregate over the displayed report range.
        // Note: until_week clamping to weeks_in_year is done inside get_report_for_employee.
        let report = self
            .get_report_for_employee(sales_person_id, year, until_week, context, tx)
            .await?;

        // Flatten all per-week days and apply the RPT-01 pure aggregate fn.
        let all_days: Vec<WorkingHoursDay> = report
            .by_week
            .iter()
            .flat_map(|w| w.days.iter().cloned())
            .collect();
        // D-47-BE: counted_calendar_weeks = number of report weeks (year+until_week
        // clamped inside get_report_for_employee); one row per counted week.
        let counted_calendar_weeks = report.by_week.len() as u32;
        let stats =
            service::reporting::weekday_attendance_distribution(&all_days, counted_calendar_weeks);
        Ok(Some(stats))
    }
}

/// Phase 64 (PSOLL-01, D-64-06) — verbatim aus `weight_for_week` extrahiert.
///
/// Liefert `(num_potential_workdays_in_week, all_potential_workdays)` fuer eine
/// ISO-Woche und eine Vertragszeile. Der Koerper ist wortwoertlich der Block, der
/// bis Phase 64 inline in `weight_for_week` stand — inklusive aller fuenf
/// Randwochen-Zweige (ausserhalb des Vertrags, Ein-Wochen-Vertrag, From-Woche,
/// To-Woche, Vollwoche).
///
/// **Bewusst KEIN Guard fuer `all_potential_workdays == 0`.** Eine Vertragszeile
/// ohne einen einzigen gesetzten Wochentag ergibt `relation = 0/0 = NaN`. Das ist
/// vorbestehendes Verhalten aus `weight_for_week` v1 und bleibt unangetastet; die
/// Gates der beiden Planungs-Soll-Stellen fangen es, weil `NaN > 0.0` `false` ist.
///
/// Der Zweck der Extraktion: `weight_for_week` (bezahlter Anteil) und
/// `committed_voluntary_weight_for_week` (ehrenamtliche Zusage) lesen `relation`
/// aus EINER Quelle und koennen deshalb nicht auseinanderdriften.
fn potential_workdays_for_week(
    year: u32,
    week: u8,
    employee_work_details: &EmployeeWorkDetails,
) -> (usize, u8) {
    let workdays: Arc<[time::Weekday]> = employee_work_details.potential_weekday_list();
    let all_potential_workdays = workdays.len() as u8;

    // Remove the workdays that are outside of the employee's contract.
    let workdays: Arc<[DayOfWeek]> = if year < employee_work_details.from_year
        || year > employee_work_details.to_year
        || (year == employee_work_details.from_year && week < employee_work_details.from_calendar_week)
        || (year == employee_work_details.to_year && week > employee_work_details.to_calendar_week)
    {
        Arc::new([])
    } else if employee_work_details.from_year == employee_work_details.to_year
        && employee_work_details.from_calendar_week == employee_work_details.to_calendar_week
    {
        workdays
            .iter()
            .map(|workday| DayOfWeek::from(*workday))
            .filter(|workday| *workday >= employee_work_details.from_day_of_week && *workday <= employee_work_details.to_day_of_week)
            .collect()
    } else if year == employee_work_details.from_year
        && week == employee_work_details.from_calendar_week
    {
        workdays
            .iter()
            .map(|workday| DayOfWeek::from(*workday))
            .filter(|workday| *workday >= employee_work_details.from_day_of_week)
            .collect()
    } else if year == employee_work_details.to_year
        && week == employee_work_details.to_calendar_week
    {
        workdays
            .iter()
            .map(|workday| DayOfWeek::from(*workday))
            .filter(|workday| *workday <= employee_work_details.to_day_of_week)
            .collect()
    } else {
        workdays
            .iter()
            .map(|workday| DayOfWeek::from(*workday))
            .collect()
    };

    let num_potential_workdays_in_week = workdays.iter().count();
    (num_potential_workdays_in_week, all_potential_workdays)
}

/// Phase 64 (PSOLL-01, D-64-05 / D-64-06) — der Wochen-Betrag der ehrenamtlichen
/// **Zusage** fuer das Planungs-Soll.
///
/// `committed_voluntary * relation`, mit **demselben** `relation`, mit dem der
/// bezahlte Anteil in `weight_for_week` skaliert wird (gemeinsame Quelle:
/// [`potential_workdays_for_week`]).
///
/// **Warum diese Skalierung [D-64-06].** Fuer eine Randwoche (Vertrag Mo–Fr, endet
/// Mittwoch, Zusage 7.0) liefern die drei Kandidaten drei verschiedene Zahlen:
/// - `committed_voluntary_for_calendar_week` (SUM ohne Skalierung): **7.0** —
///   meldet die ganze Wochenzusage fuer eine Woche, die der Vertrag nur zu drei
///   Fuenfteln abdeckt. Verworfen.
/// - `committed_voluntary_prorata_for_week` (`committed_voluntary / 7.0` je Tag,
///   D-F2-01): **3.0** (3/7) — mischt zwei Skalierungen in EINER angezeigten Zahl
///   (Kalendertage gegen Werktage) und unterstellt, dass eine Mo–Fr-Kraft ihr
///   Ehrenamt auch am Wochenende leistet. Verworfen.
/// - diese fn: **4.2** (3/5) — eine Skalierung fuer die ganze Zahl, und die
///   werktags-basierten Reduktionsterme (Abwesenheitsstunden je Werktag) passen
///   in der Einheit dazu. **Gewaehlt.**
///
/// **Warum die F2-Soll-Semantik hier NICHT gilt.**
/// `committed_voluntary_target_in_range` ist **whole-week-out** (D-54.5-01): eine
/// ISO-Woche mit *einem* Abwesenheitstag traegt **0** bei. Fuer das F2-Soll ist das
/// richtig — es ist eine **Bilanz**groesse und stellt Ist/Soll-Symmetrie her. Fuer
/// das Planungs-Soll waere es falsch: ein Urlaubstag wuerde die ganze Wochenzusage
/// loeschen, waehrend der bezahlte Anteil nur einen Tag verliert. D-64-05 verlangt
/// *proportional*, nicht alles-oder-nichts. Planungs-Soll und F2-Soll **duerfen**
/// sich an Randwochen unterscheiden — das ist gewollt und mit
/// `committed_voluntary_weight_pins_relation_scaling_d_64_06` festgenagelt, keine
/// Drift zum Aufraeumen.
pub fn committed_voluntary_weight_for_week(
    year: u32,
    week: u8,
    employee_work_details: &EmployeeWorkDetails,
) -> f32 {
    let (num_potential_workdays_in_week, all_potential_workdays) =
        potential_workdays_for_week(year, week, employee_work_details);
    let relation = num_potential_workdays_in_week as f32 / all_potential_workdays as f32;
    employee_work_details.committed_voluntary * relation
}

fn weight_for_week(
    year: u32,
    week: u8,
    employee_work_details: &EmployeeWorkDetails,
) -> (f32, f32, u8, f32) {
    // Phase 64: die Ermittlung der in der Woche liegenden Vertrags-Werktage steht
    // jetzt in `potential_workdays_for_week` — wortwoertlich derselbe Block, damit
    // `committed_voluntary_weight_for_week` dasselbe `relation` liest.
    let (num_potential_workdays_in_week, all_potential_workdays) =
        potential_workdays_for_week(year, week, employee_work_details);
    let relation = num_potential_workdays_in_week as f32 / all_potential_workdays as f32;
    (
        if employee_work_details.is_dynamic { 0.0 } else {
            employee_work_details.expected_hours * relation
        },
        employee_work_details.expected_hours * relation,
        num_potential_workdays_in_week as u8,
        employee_work_details.workdays_per_week as f32 * relation,
    )
}

/// `is_paid`: ob die Person bezahlt ist (`SalesPerson::is_paid`). Unbezahlte
/// Freiwillige halten seit Phase 17 ebenfalls `EmployeeWorkDetails`-Zeilen
/// (siehe `billing_period_report.rs`, D-GATING-STYLE) — fuer sie sind
/// Schichtplan-Stunden aber Ehrenamt und kein bezahltes Soll=Ist. Diese
/// Funktion ist der EINZIGE der drei Konstruktionsorte, der unbezahlte
/// Personen ueberhaupt sieht: `assemble_weeks` und
/// `get_reports_for_all_employees` filtern sie vorher heraus. Deshalb bleibt
/// das Flag hier lokal statt die beiden anderen Stellen mitzuziehen.
#[allow(clippy::too_many_arguments)]
fn hours_per_week(
    shiftplan_hours_list: &Arc<[ShiftplanReportDay]>,
    extra_hours_list: &Arc<[ExtraHours]>,
    working_hours: &[EmployeeWorkDetails],
    derived_absence: &std::collections::BTreeMap<time::Date, service::absence::ResolvedAbsence>,
    derived_holiday: &std::collections::HashMap<time::Date, f32>,
    from_date: ShiftyDate,
    to_date: ShiftyDate,
    is_paid: bool,
) -> Result<Arc<[GroupedReportHours]>, ServiceError> {
    let from_week = from_date.as_shifty_week();
    let to_week = to_date.as_shifty_week();

    let mut weeks: Vec<GroupedReportHours> = Vec::new();
    for week in from_week.iter_until(&to_week) {
        tracing::info!("Week: {}, Year: {}", week.week, week.year);
        let filtered_extra_hours_list = extra_hours_list
            .iter()
            .filter(|eh| eh.to_date().as_shifty_week() == week)
            .collect::<Vec<_>>();
        let filtered_shiftplan_hours_list = shiftplan_hours_list
            .iter()
            .filter(|r| {
                if let Ok(date) = r.to_date() {
                    date.as_shifty_week() == week
                } else {
                    false
                }
            })
            .inspect(|r: &&ShiftplanReportDay| {
                tracing::info!("{:?} - {:?}", r.to_date(), r);
            })
            .collect::<Vec<_>>();
        let raw_shiftplan_hours = filtered_shiftplan_hours_list
            .iter()
            .map(|r: &&ShiftplanReportDay| r.hours)
            .sum::<f32>();
        let (working_hours_for_week, dynamic_working_hours_for_week, days_per_week, workdays_per_week) =
            find_working_hours_for_calendar_week(working_hours, week.year, week.week)
                .map(|wh| weight_for_week(week.year, week.week,
                    &wh.with_to_date(
                        wh.to_date()
                            .unwrap_or(to_date)
                            .min(to_date)
                        ).with_from_date(
                            wh.from_date()
                                .unwrap_or(from_date)
                                .max(from_date)
                        )
                    ))
                .fold(
                    (0.0f32, 0.0f32, 0u8, 0f32),
                    |(working_hours_acc, dynamic_working_hours_acc, days_per_week_acc, workdays_per_week_acc),
                     (wh, dwh, dpw, wpw)| {
                        (
                            working_hours_acc + wh,
                            dynamic_working_hours_acc + dwh,
                            days_per_week_acc + dpw,
                            workdays_per_week_acc + wpw,
                        )
                    },
                );
        let cap_active = find_working_hours_for_calendar_week(working_hours, week.year, week.week)
            .any(|wh| wh.cap_planned_hours_to_expected);
        // User-Regel (quick-260624-ujk): Eine KW OHNE EmployeeWorkDetails-Zeile bedeutet,
        // dass der Mitarbeiter in dieser Woche KEINEN Vertrag hat. Geleistete Shiftplan-Stunden
        // sind dann Ehrenamt (volunteer), kein bezahltes Soll=Ist. Das unterscheidet sich vom
        // dynamischen Vertrag (Zeile vorhanden, expected=0): dort gilt weiterhin Soll=Ist.
        //
        // Abgrenzung booking_information-Band-Logik: Die booking_information-Baender
        // (committed_voluntary Band 1, volunteer_surplus Band 2) sind auf is_paid=false
        // (unbezahlte Freiwillige) gegated. Dieser Pfad betrifft bezahlte Mitarbeiter
        // ohne Vertragszeile. Beide Pfade sind disjunkt — keine Doppelzaehlung.
        let has_contract_row =
            find_working_hours_for_calendar_week(working_hours, week.year, week.week)
                .next()
                .is_some();
        let (shiftplan_hours, auto_volunteer_hours) =
            apply_weekly_cap(cap_active, raw_shiftplan_hours, working_hours_for_week);
        // no-contract: shiftplan-Stunden gehen NICHT in overall, sondern als Ehrenamt.
        // dynamic (has_contract_row && working_hours_for_week == 0): shiftplan_paid bleibt shiftplan_hours (Soll=Ist).
        // VOL-LIST-02: `has_contract_row` allein reicht als Praedikat nicht.
        // Eine unbezahlte Freiwillige MIT Vertragszeile (`expected_hours = 0`,
        // `committed_voluntary > 0`) fiel durch beide Raster: ueber
        // `no_contract_volunteer` kam sie nicht herein (Zeile existiert), ueber
        // `auto_volunteer_hours` nur bei gesetztem
        // `cap_planned_hours_to_expected`. Ihre eingetragenen Schichtplan-
        // Stunden landeten damit in `shiftplan_paid` und ihr `volunteer_hours`
        // blieb 0 -- in der Freiwilligen-Uebersicht sichtbar als "Eingetragen:
        // 0" trotz Buchung. Das Contract-Modal zeigt `committed_voluntary`
        // bereits bei `expected_hours == 0` an (D-01), ohne den Cap zu
        // verlangen, diese Kombination ist also der Normalfall und nicht die
        // Ausnahme.
        //
        // Bezahlte Personen sind unberuehrt: fuer `is_paid == true` ist
        // `paid_contract_week == has_contract_row`, der Ausdruck also wortgleich
        // zum alten Verhalten.
        let paid_contract_week = has_contract_row && is_paid;
        let shiftplan_paid = if paid_contract_week { shiftplan_hours } else { 0.0 };
        let volunteer_from_shiftplan = if paid_contract_week { 0.0 } else { shiftplan_hours };
        let extra_work_hours = filtered_extra_hours_list
            .iter()
            .filter(|eh| eh.category.as_report_type() == ReportType::WorkingHours)
            .map(|eh| eh.amount)
            .sum::<f32>();
        // Phase 57 (CR-03): Anteil von `extra_work_hours`, der aus einem
        // Rebooking-Paar stammt. Gebraucht ausschliesslich fuer den
        // Soll=Ist-Zweig des dynamischen Vertrags (siehe expected_hours unten) —
        // in der Balance und in `overall_hours` zaehlen diese Rows regulaer mit
        // (VOL-ACCT-04: genau das ist die Wirkung des Uebertrags).
        let rebooked_extra_work_hours = filtered_extra_hours_list
            .iter()
            .filter(|eh| {
                eh.source == ExtraHoursSource::Rebooking
                    && eh.category.as_report_type() == ReportType::WorkingHours
            })
            .map(|eh| eh.amount)
            .sum::<f32>();
        let absence_hours = if working_hours_for_week <= 0.0 {
            0.0f32
        } else {
            filtered_extra_hours_list
                .iter()
                .filter(|eh| eh.category.as_report_type() == ReportType::AbsenceHours)
                .map(|eh| eh.amount)
                .sum::<f32>()
        };
        // Gap 2 (Phase 8.4 / WR-01): absence_period-derived Stunden dieser Woche summieren.
        // Alle drei derived-Kategorien (V/S/U) sind AbsenceHours -> reduzieren expected symmetrisch.
        // Nur wenn working_hours_for_week > 0 (gleiche Bedingung wie absence_hours oben).
        let derived_absence_hours = if working_hours_for_week <= 0.0 {
            0.0f32
        } else {
            derived_absence
                .iter()
                .filter(|(d, _)| ShiftyDate::from(**d).as_shifty_week() == week)
                .map(|(_, r)| r.hours)
                .sum::<f32>()
        };
        let absence_hours = absence_hours + derived_absence_hours;

        // Phase 25 (HOL-01/02 injection point 1a): add derived holiday hours
        // for this ISO week. Holiday is AbsenceHours-typed, so derived hours
        // must be added to BOTH holiday_hours AND absence_hours to correctly
        // reduce expected_hours/balance (Pitfall 3). Gated by working_hours_for_week
        // like absence_hours above (no credit in contract-less/dynamic weeks).
        let derived_holiday_for_week: f32 = if working_hours_for_week <= 0.0 {
            0.0
        } else {
            derived_holiday
                .iter()
                .filter(|(date, _)| ShiftyDate::from(**date).as_shifty_week() == week)
                .map(|(_, h)| h)
                .sum()
        };
        let absence_hours = absence_hours + derived_holiday_for_week;

        let mut day_list = filtered_extra_hours_list
            .iter()
            .map(|eh| {
                Ok(WorkingHoursDay {
                    date: eh.date_time.date(),
                    hours: eh.amount,
                    category: (&eh.category).into(),
                })
            })
            .chain(
                filtered_shiftplan_hours_list
                    .iter()
                    .map(|working_hours_day| {
                        Ok::<WorkingHoursDay, ServiceError>(WorkingHoursDay {
                            date: time::Date::from_iso_week_date(
                                week.year as i32,
                                working_hours_day.calendar_week,
                                time::Weekday::Sunday
                                    .nth_next(working_hours_day.day_of_week.to_number()),
                            )?,
                            hours: working_hours_day.hours,
                            category: ExtraHoursReportCategory::Shiftplan,
                        })
                    }),
            )
            .collect::<Result<Vec<WorkingHoursDay>, ServiceError>>()?;
        day_list.sort_by_key(|day| day.date);
        // Drei Faelle (quick-260624-ujk):
        // 1. !has_contract_row: Ehrenamt-Pfad — expected=0, shiftplan NICHT in overall.
        // 2. has_contract_row && working_hours_for_week == 0 (dynamisch): Soll=Ist — expected = shiftplan + extra.
        // 3. has_contract_row && working_hours_for_week > 0: Normal — expected = Vertragsstunden.
        //
        // Phase 57 (CR-03): Im Soll=Ist-Zweig werden Rebooking-getaggte
        // WorkingHours-Rows aus dem SOLL herausgerechnet — symmetrisch zur
        // Ausnahme in `assemble_weeks` (dort wird das `-h`-VolunteerWork-Bein aus
        // der `availability()`-Summe genommen). Ohne diese Bereinigung hebt das
        // `+h`-ExtraWork-Bein zugleich `overall` UND `expected`, die Balance
        // bleibt also neutral — waehrend das `-h`-VolunteerWork-Bein
        // `volunteer_hours` sehr wohl senkt. Netto verlassen `h` Stunden das
        // Ehrenamt-Konto, ohne im bezahlten Konto anzukommen (Stunden
        // verschwinden). Vor Phase 57 war das Paar hier durch den pauschalen
        // Marker-Filter ein harmloses No-op; die Filter-Entfernung (VOL-ACCT-04,
        // D-57-06) hat den Fehler freigelegt.
        //
        // Die Bereinigung betrifft AUSSCHLIESSLICH das Soll dieses Zweigs —
        // `overall_hours` und `balance` zaehlen die Row unveraendert, sonst waere
        // der Uebertrag hier wieder wirkungslos.
        // `paid_contract_week` statt `has_contract_row` -- zwingend gemeinsam mit
        // `shiftplan_paid` oben: wuerde das Soll weiter in den Soll=Ist-Zweig
        // laufen (Vertragszeile vorhanden, `working_hours_for_week == 0`),
        // stuende einem Soll von `shiftplan_hours` ein `overall` von 0
        // gegenueber -- die Balance der Freiwilligen waere dann faelschlich
        // negativ. Mit dem Ehrenamt-Zweig bleibt sie wie bisher 0.
        let expected_hours = if !paid_contract_week {
            0.0
        } else if working_hours_for_week == 0.0 {
            shiftplan_hours + extra_work_hours - rebooked_extra_work_hours
        } else {
            working_hours_for_week
        };

        let custom_extra_hours: Arc<[service::reporting::CustomExtraHours]> = {
            let mut map: HashMap<(Uuid, Arc<str>), f32> = HashMap::new();
            for eh_entry in filtered_extra_hours_list.iter() {
                if let ExtraHoursCategory::CustomExtraHours(lazy_load_custom_def) =
                    &eh_entry.category
                {
                    if let Some(custom_def) = lazy_load_custom_def.get() {
                        let key = (custom_def.id, custom_def.name.clone());
                        *map.entry(key).or_insert(0.0) += eh_entry.amount;
                    }
                }
            }
            map.into_iter()
                .map(|((id, name), hours)| service::reporting::CustomExtraHours { id, name, hours })
                .collect::<Vec<_>>()
                .into()
        };

        // UV-05 / D-18-03: per-week derived absence hours split by category, UNGATED.
        // These feed the DISPLAY/DAYS fields (vacation_days/sick_leave_days/absence_days),
        // independent of working_hours_for_week — so contract-less/dynamic weeks still show
        // their converted absence days. This is SEPARATE from `derived_absence_hours` (line
        // ~1139) which is gated and only reduces expected/balance (D-18-05: do NOT change that).
        let (derived_vacation_hours, derived_sick_leave_hours, derived_unpaid_leave_hours) =
            derived_absence
                .iter()
                .filter(|(d, _)| ShiftyDate::from(**d).as_shifty_week() == week)
                .fold((0.0f32, 0.0f32, 0.0f32), |(v, s, u), (_, r)| {
                    match r.category {
                        service::absence::AbsenceCategory::Vacation => (v + r.hours, s, u),
                        service::absence::AbsenceCategory::SickLeave => (v, s + r.hours, u),
                        service::absence::AbsenceCategory::UnpaidLeave => (v, s, u + r.hours),
                    }
                });

        weeks.push(GroupedReportHours {
            from: week.as_date(DayOfWeek::Monday).max(from_date),
            to: week.as_date(DayOfWeek::Sunday).min(to_date),
            year: week.year,
            week: week.week,
            contract_weekly_hours: dynamic_working_hours_for_week,
            expected_hours: expected_hours - absence_hours,
            dynamic_hours: dynamic_working_hours_for_week - absence_hours,
            // no-contract (quick-260624-ujk): shiftplan_paid=0 fuer vertraglose Wochen;
            // ExtraWork bleibt in overall (explizit erfasste bezahlte Leistung).
            overall_hours: shiftplan_paid + extra_work_hours,
            balance: shiftplan_paid + extra_work_hours - expected_hours + absence_hours,
            shiftplan_hours: shiftplan_paid,
            days_per_week,
            workdays_per_week,
            extra_work_hours: filtered_extra_hours_list
                .iter()
                .filter(|eh| eh.category == ExtraHoursCategory::ExtraWork)
                .map(|eh| eh.amount)
                .sum(),
            vacation_hours: filtered_extra_hours_list
                .iter()
                .filter(|eh| eh.category == ExtraHoursCategory::Vacation)
                .map(|eh| eh.amount)
                .sum::<f32>()
                + derived_vacation_hours,
            sick_leave_hours: filtered_extra_hours_list
                .iter()
                .filter(|eh| eh.category == ExtraHoursCategory::SickLeave)
                .map(|eh| eh.amount)
                .sum::<f32>()
                + derived_sick_leave_hours,
            // Phase 25 (injection point 1a): manual Holiday hours + derived-for-week.
            // The derived amount was already added to absence_hours above (Pitfall 3).
            holiday_hours: filtered_extra_hours_list
                .iter()
                .filter(|eh| eh.category == ExtraHoursCategory::Holiday)
                .map(|eh| eh.amount)
                .sum::<f32>()
                + derived_holiday_for_week,
            unpaid_leave_hours: filtered_extra_hours_list
                .iter()
                .filter(|eh| eh.category == ExtraHoursCategory::UnpaidLeave)
                .map(|eh| eh.amount)
                .sum::<f32>()
                + derived_unpaid_leave_hours,
            // no-contract (quick-260624-ujk): no_contract_volunteer traegt die Shiftplan-Stunden
            // vertragloser Wochen als Ehrenamt bei (+ manuelle VolunteerWork + auto_volunteer vom Cap).
            volunteer_hours: filtered_extra_hours_list
                .iter()
                .filter(|eh| eh.category == ExtraHoursCategory::VolunteerWork)
                .map(|eh| eh.amount)
                .sum::<f32>()
                + auto_volunteer_hours
                + volunteer_from_shiftplan,
            custom_extra_hours,
            days: day_list.iter().cloned().collect(),
        });
    }
    Ok(weeks.into())
}

#[cfg(test)]
mod test_dynamic_vacation_days {
    use super::*;
    use shifty_utils::DayOfWeek;
    use time::macros::datetime;
    use uuid::Uuid;

    fn create_work_details(is_dynamic: bool) -> EmployeeWorkDetails {
        EmployeeWorkDetails {
            id: Uuid::new_v4(),
            sales_person_id: Uuid::new_v4(),
            expected_hours: 40.0,
            from_day_of_week: DayOfWeek::Monday,
            from_calendar_week: 1,
            from_year: 2024,
            to_day_of_week: DayOfWeek::Sunday,
            to_calendar_week: 52,
            to_year: 2024,
            workdays_per_week: 5,
            is_dynamic,
            cap_planned_hours_to_expected: false,
            committed_voluntary: 0.0,
            monday: true,
            tuesday: true,
            wednesday: true,
            thursday: true,
            friday: true,
            saturday: false,
            sunday: false,
            vacation_days: 30,
            created: Some(datetime!(2024-01-01 10:00:00)),
            deleted: None,
            version: Uuid::new_v4(),
        }
    }

    fn create_vacation_extra_hours(date: time::PrimitiveDateTime, amount: f32) -> ExtraHours {
        ExtraHours {
            id: Uuid::new_v4(),
            sales_person_id: Uuid::new_v4(),
            amount,
            category: ExtraHoursCategory::Vacation,
            description: "Vacation".into(),
            date_time: date,
            created: Some(datetime!(2024-01-01 10:00:00)),
            deleted: None,
            version: Uuid::new_v4(),
            source: service::extra_hours::ExtraHoursSource::Manual,
        }
    }

    fn create_shiftplan_day(year: u32, week: u8, day: DayOfWeek, hours: f32) -> ShiftplanReportDay {
        ShiftplanReportDay {
            sales_person_id: Uuid::new_v4(),
            hours,
            year,
            calendar_week: week,
            day_of_week: day,
        }
    }

    /// Dynamic employee takes a full week of vacation (40h).
    /// Expected: 5 vacation days (40h / (40h/5days) = 5).
    #[test]
    fn test_dynamic_employee_full_week_vacation() {
        let work_details = create_work_details(true);
        // Week 10 of 2024: Mon=March 4, Sun=March 10
        let from = ShiftyDate::new(2024, 10, DayOfWeek::Monday).unwrap();
        let to = ShiftyDate::new(2024, 10, DayOfWeek::Sunday).unwrap();

        let extra_hours: Arc<[ExtraHours]> = Arc::new([
            create_vacation_extra_hours(datetime!(2024-03-04 08:00:00), 8.0),
            create_vacation_extra_hours(datetime!(2024-03-05 08:00:00), 8.0),
            create_vacation_extra_hours(datetime!(2024-03-06 08:00:00), 8.0),
            create_vacation_extra_hours(datetime!(2024-03-07 08:00:00), 8.0),
            create_vacation_extra_hours(datetime!(2024-03-08 08:00:00), 8.0),
        ]);

        let shiftplan: Arc<[ShiftplanReportDay]> = Arc::new([]);

        let result = hours_per_week(&shiftplan, &extra_hours, &[work_details], &std::collections::BTreeMap::new(), &std::collections::HashMap::new(), from, to, true).unwrap();
        assert_eq!(result.len(), 1);

        let week = &result[0];
        assert_eq!(week.vacation_hours, 40.0);
        assert!(
            week.vacation_days() > 0.0,
            "Dynamic employee should have vacation_days > 0, got {}",
            week.vacation_days()
        );
        assert!(
            (week.vacation_days() - 5.0).abs() < 0.01,
            "Expected 5.0 vacation days, got {}",
            week.vacation_days()
        );
    }

    /// Dynamic employee takes partial vacation (8h) and works 32h.
    /// Expected: 1 vacation day (8h / (40h/5days) = 1).
    #[test]
    fn test_dynamic_employee_partial_vacation() {
        let work_details = create_work_details(true);
        let from = ShiftyDate::new(2024, 10, DayOfWeek::Monday).unwrap();
        let to = ShiftyDate::new(2024, 10, DayOfWeek::Sunday).unwrap();

        let extra_hours: Arc<[ExtraHours]> = Arc::new([
            create_vacation_extra_hours(datetime!(2024-03-04 08:00:00), 8.0),
        ]);

        let shiftplan: Arc<[ShiftplanReportDay]> = Arc::new([
            create_shiftplan_day(2024, 10, DayOfWeek::Tuesday, 8.0),
            create_shiftplan_day(2024, 10, DayOfWeek::Wednesday, 8.0),
            create_shiftplan_day(2024, 10, DayOfWeek::Thursday, 8.0),
            create_shiftplan_day(2024, 10, DayOfWeek::Friday, 8.0),
        ]);

        let result = hours_per_week(&shiftplan, &extra_hours, &[work_details], &std::collections::BTreeMap::new(), &std::collections::HashMap::new(), from, to, true).unwrap();
        assert_eq!(result.len(), 1);

        let week = &result[0];
        assert_eq!(week.vacation_hours, 8.0);
        assert!(
            (week.vacation_days() - 1.0).abs() < 0.01,
            "Expected 1.0 vacation day, got {}",
            week.vacation_days()
        );
    }

    /// Dynamic employee balance should still be forced to 0.
    #[test]
    fn test_dynamic_employee_balance_zero() {
        let work_details = create_work_details(true);
        let from = ShiftyDate::new(2024, 10, DayOfWeek::Monday).unwrap();
        let to = ShiftyDate::new(2024, 10, DayOfWeek::Sunday).unwrap();

        let extra_hours: Arc<[ExtraHours]> = Arc::new([]);

        let shiftplan: Arc<[ShiftplanReportDay]> = Arc::new([
            create_shiftplan_day(2024, 10, DayOfWeek::Monday, 8.0),
            create_shiftplan_day(2024, 10, DayOfWeek::Tuesday, 8.0),
            create_shiftplan_day(2024, 10, DayOfWeek::Wednesday, 8.0),
        ]);

        let result = hours_per_week(&shiftplan, &extra_hours, &[work_details], &std::collections::BTreeMap::new(), &std::collections::HashMap::new(), from, to, true).unwrap();
        assert_eq!(result.len(), 1);

        let week = &result[0];
        // For dynamic employees, balance = shiftplan + extra_work - expected + absence
        // where expected = shiftplan + extra_work (since working_hours_for_week == 0)
        // so balance = 24 + 0 - 24 + 0 = 0
        assert!(
            week.balance.abs() < 0.01,
            "Dynamic employee balance should be ~0, got {}",
            week.balance
        );
    }

    /// Non-dynamic employee vacation days should work as before.
    #[test]
    fn test_non_dynamic_employee_vacation_unchanged() {
        let work_details = create_work_details(false);
        let from = ShiftyDate::new(2024, 10, DayOfWeek::Monday).unwrap();
        let to = ShiftyDate::new(2024, 10, DayOfWeek::Sunday).unwrap();

        let extra_hours: Arc<[ExtraHours]> = Arc::new([
            create_vacation_extra_hours(datetime!(2024-03-04 08:00:00), 8.0),
            create_vacation_extra_hours(datetime!(2024-03-05 08:00:00), 8.0),
        ]);

        let shiftplan: Arc<[ShiftplanReportDay]> = Arc::new([
            create_shiftplan_day(2024, 10, DayOfWeek::Wednesday, 8.0),
            create_shiftplan_day(2024, 10, DayOfWeek::Thursday, 8.0),
            create_shiftplan_day(2024, 10, DayOfWeek::Friday, 8.0),
        ]);

        let result = hours_per_week(&shiftplan, &extra_hours, &[work_details], &std::collections::BTreeMap::new(), &std::collections::HashMap::new(), from, to, true).unwrap();
        assert_eq!(result.len(), 1);

        let week = &result[0];
        assert_eq!(week.vacation_hours, 16.0);
        assert!(
            (week.vacation_days() - 2.0).abs() < 0.01,
            "Expected 2.0 vacation days for non-dynamic, got {}",
            week.vacation_days()
        );
    }

    fn create_unpaid_leave_extra_hours(date: time::PrimitiveDateTime, amount: f32) -> ExtraHours {
        ExtraHours {
            id: Uuid::new_v4(),
            sales_person_id: Uuid::new_v4(),
            amount,
            category: ExtraHoursCategory::UnpaidLeave,
            description: "Unpaid leave".into(),
            date_time: date,
            created: Some(datetime!(2024-01-01 10:00:00)),
            deleted: None,
            version: Uuid::new_v4(),
            source: service::extra_hours::ExtraHoursSource::Manual,
        }
    }

    #[test]
    fn test_unpaid_leave_tracked_separately() {
        let work_details = create_work_details(false);
        let from = ShiftyDate::new(2024, 10, DayOfWeek::Monday).unwrap();
        let to = ShiftyDate::new(2024, 10, DayOfWeek::Sunday).unwrap();

        let extra_hours: Arc<[ExtraHours]> = Arc::new([
            create_vacation_extra_hours(datetime!(2024-03-04 08:00:00), 8.0),
            create_unpaid_leave_extra_hours(datetime!(2024-03-05 08:00:00), 8.0),
        ]);

        let shiftplan: Arc<[ShiftplanReportDay]> = Arc::new([]);

        let result = hours_per_week(&shiftplan, &extra_hours, &[work_details], &std::collections::BTreeMap::new(), &std::collections::HashMap::new(), from, to, true).unwrap();
        let week = &result[0];
        assert_eq!(week.vacation_hours, 8.0);
        assert_eq!(week.unpaid_leave_hours, 8.0);
    }

    #[test]
    fn test_unpaid_leave_does_not_affect_vacation_days() {
        let work_details = create_work_details(false);
        let from = ShiftyDate::new(2024, 10, DayOfWeek::Monday).unwrap();
        let to = ShiftyDate::new(2024, 10, DayOfWeek::Sunday).unwrap();

        let extra_hours: Arc<[ExtraHours]> = Arc::new([
            create_vacation_extra_hours(datetime!(2024-03-04 08:00:00), 24.0),
            create_unpaid_leave_extra_hours(datetime!(2024-03-05 08:00:00), 16.0),
        ]);

        let shiftplan: Arc<[ShiftplanReportDay]> = Arc::new([]);

        let result = hours_per_week(&shiftplan, &extra_hours, &[work_details], &std::collections::BTreeMap::new(), &std::collections::HashMap::new(), from, to, true).unwrap();
        let week = &result[0];
        // Vacation days should only consider vacation hours (24h / 8h per day = 3 days)
        assert!(
            (week.vacation_days() - 3.0).abs() < 0.01,
            "Expected 3.0 vacation days, got {}",
            week.vacation_days()
        );
    }

    #[test]
    fn test_unpaid_leave_included_in_absence_days() {
        let work_details = create_work_details(false);
        let from = ShiftyDate::new(2024, 10, DayOfWeek::Monday).unwrap();
        let to = ShiftyDate::new(2024, 10, DayOfWeek::Sunday).unwrap();

        let extra_hours: Arc<[ExtraHours]> = Arc::new([
            create_vacation_extra_hours(datetime!(2024-03-04 08:00:00), 8.0),
            create_unpaid_leave_extra_hours(datetime!(2024-03-05 08:00:00), 8.0),
        ]);

        let shiftplan: Arc<[ShiftplanReportDay]> = Arc::new([]);

        let result = hours_per_week(&shiftplan, &extra_hours, &[work_details], &std::collections::BTreeMap::new(), &std::collections::HashMap::new(), from, to, true).unwrap();
        let week = &result[0];
        // absence_days = (vacation 8 + sick 0 + holiday 0 + unpaid_leave 8) / 8 hours_per_day = 2
        assert!(
            (week.absence_days() - 2.0).abs() < 0.01,
            "Expected 2.0 absence days, got {}",
            week.absence_days()
        );
    }

    #[test]
    fn test_unpaid_leave_reduces_expected_hours() {
        let work_details = create_work_details(false);
        let from = ShiftyDate::new(2024, 10, DayOfWeek::Monday).unwrap();
        let to = ShiftyDate::new(2024, 10, DayOfWeek::Sunday).unwrap();

        let extra_hours: Arc<[ExtraHours]> = Arc::new([
            create_unpaid_leave_extra_hours(datetime!(2024-03-04 08:00:00), 8.0),
        ]);

        let shiftplan: Arc<[ShiftplanReportDay]> = Arc::new([
            create_shiftplan_day(2024, 10, DayOfWeek::Tuesday, 8.0),
            create_shiftplan_day(2024, 10, DayOfWeek::Wednesday, 8.0),
            create_shiftplan_day(2024, 10, DayOfWeek::Thursday, 8.0),
            create_shiftplan_day(2024, 10, DayOfWeek::Friday, 8.0),
        ]);

        let result = hours_per_week(&shiftplan, &extra_hours, &[work_details], &std::collections::BTreeMap::new(), &std::collections::HashMap::new(), from, to, true).unwrap();
        let week = &result[0];
        // Expected hours: 40 (contract) - 8 (unpaid leave absence) = 32
        assert!(
            (week.expected_hours - 32.0).abs() < 0.01,
            "Expected 32.0 expected hours, got {}",
            week.expected_hours
        );
        // Balance should be neutral: overall(32) - expected(32) = 0
        assert!(
            week.balance.abs() < 0.01,
            "Expected ~0 balance, got {}",
            week.balance
        );
    }
}

#[cfg(test)]
mod test_weekly_planned_hours_cap {
    use super::*;
    use service::extra_hours::{Availability, ExtraHoursCategory, ReportType};
    use shifty_utils::DayOfWeek;
    use time::macros::datetime;
    use uuid::Uuid;

    fn make_work_details(
        expected_hours: f32,
        cap: bool,
        from_year: u32,
        from_week: u8,
        to_year: u32,
        to_week: u8,
    ) -> EmployeeWorkDetails {
        EmployeeWorkDetails {
            id: Uuid::new_v4(),
            sales_person_id: Uuid::new_v4(),
            expected_hours,
            from_day_of_week: DayOfWeek::Monday,
            from_calendar_week: from_week,
            from_year,
            to_day_of_week: DayOfWeek::Sunday,
            to_calendar_week: to_week,
            to_year,
            workdays_per_week: 5,
            is_dynamic: false,
            cap_planned_hours_to_expected: cap,
            committed_voluntary: 0.0,
            monday: true,
            tuesday: true,
            wednesday: true,
            thursday: true,
            friday: true,
            saturday: false,
            sunday: false,
            vacation_days: 0,
            created: Some(datetime!(2024-01-01 10:00:00)),
            deleted: None,
            version: Uuid::new_v4(),
        }
    }

    fn make_extra_hours(
        date: time::PrimitiveDateTime,
        amount: f32,
        category: ExtraHoursCategory,
    ) -> ExtraHours {
        ExtraHours {
            id: Uuid::new_v4(),
            sales_person_id: Uuid::new_v4(),
            amount,
            category,
            description: "".into(),
            date_time: date,
            created: Some(datetime!(2024-01-01 10:00:00)),
            deleted: None,
            version: Uuid::new_v4(),
            source: service::extra_hours::ExtraHoursSource::Manual,
        }
    }

    fn make_shiftplan_day(year: u32, week: u8, day: DayOfWeek, hours: f32) -> ShiftplanReportDay {
        ShiftplanReportDay {
            sales_person_id: Uuid::new_v4(),
            hours,
            year,
            calendar_week: week,
            day_of_week: day,
        }
    }

    // --- volunteer-work-hours capability ---

    #[test]
    fn volunteer_work_maps_to_documented_report_type() {
        assert_eq!(
            ExtraHoursCategory::VolunteerWork.as_report_type(),
            ReportType::Documented
        );
    }

    #[test]
    fn volunteer_work_marks_person_available() {
        assert_eq!(
            ExtraHoursCategory::VolunteerWork.availability(),
            Availability::Available
        );
    }

    #[test]
    fn volunteer_extra_hours_excluded_from_balance_and_overall() {
        // Spec volunteer-work-hours Req 2 Scenario 2: 40h shiftplan + 5h volunteer
        // -> balance 0, overall 40, expected 40, volunteer 5
        let wd = make_work_details(40.0, false, 2024, 1, 2024, 52);
        let from = ShiftyDate::new(2024, 10, DayOfWeek::Monday).unwrap();
        let to = ShiftyDate::new(2024, 10, DayOfWeek::Sunday).unwrap();
        let extra: Arc<[ExtraHours]> = Arc::new([make_extra_hours(
            datetime!(2024-03-05 08:00:00),
            5.0,
            ExtraHoursCategory::VolunteerWork,
        )]);
        let shiftplan: Arc<[ShiftplanReportDay]> = Arc::new([
            make_shiftplan_day(2024, 10, DayOfWeek::Monday, 8.0),
            make_shiftplan_day(2024, 10, DayOfWeek::Tuesday, 8.0),
            make_shiftplan_day(2024, 10, DayOfWeek::Wednesday, 8.0),
            make_shiftplan_day(2024, 10, DayOfWeek::Thursday, 8.0),
            make_shiftplan_day(2024, 10, DayOfWeek::Friday, 8.0),
        ]);

        let result = hours_per_week(&shiftplan, &extra, &[wd], &std::collections::BTreeMap::new(), &std::collections::HashMap::new(), from, to, true).unwrap();
        let week = &result[0];
        assert!((week.balance - 0.0).abs() < 0.01, "balance was {}", week.balance);
        assert!((week.overall_hours - 40.0).abs() < 0.01, "overall was {}", week.overall_hours);
        assert!((week.expected_hours - 40.0).abs() < 0.01, "expected was {}", week.expected_hours);
        assert!((week.volunteer_hours - 5.0).abs() < 0.01, "volunteer was {}", week.volunteer_hours);
    }

    // --- weekly-planned-hours-cap capability ---

    #[test]
    fn cap_overflow_attributed_to_volunteer() {
        // Spec Req 2 Scenario 1: cap=true, expected=5, 10h bookings
        // -> shiftplan 5, volunteer 5, balance 0
        let wd = make_work_details(5.0, true, 2024, 1, 2024, 52);
        let from = ShiftyDate::new(2024, 10, DayOfWeek::Monday).unwrap();
        let to = ShiftyDate::new(2024, 10, DayOfWeek::Sunday).unwrap();
        let extra: Arc<[ExtraHours]> = Arc::new([]);
        let shiftplan: Arc<[ShiftplanReportDay]> = Arc::new([
            make_shiftplan_day(2024, 10, DayOfWeek::Monday, 5.0),
            make_shiftplan_day(2024, 10, DayOfWeek::Tuesday, 5.0),
        ]);

        let result = hours_per_week(&shiftplan, &extra, &[wd], &std::collections::BTreeMap::new(), &std::collections::HashMap::new(), from, to, true).unwrap();
        let week = &result[0];
        assert!((week.shiftplan_hours - 5.0).abs() < 0.01, "shiftplan was {}", week.shiftplan_hours);
        assert!((week.volunteer_hours - 5.0).abs() < 0.01, "volunteer was {}", week.volunteer_hours);
        assert!((week.balance - 0.0).abs() < 0.01, "balance was {}", week.balance);
    }

    #[test]
    fn cap_combined_with_manual_volunteer() {
        // Spec Req 2 Scenario 2: cap=true, expected=5, 10h bookings + 2h manual volunteer
        // -> volunteer 7, balance 0
        let wd = make_work_details(5.0, true, 2024, 1, 2024, 52);
        let from = ShiftyDate::new(2024, 10, DayOfWeek::Monday).unwrap();
        let to = ShiftyDate::new(2024, 10, DayOfWeek::Sunday).unwrap();
        let extra: Arc<[ExtraHours]> = Arc::new([make_extra_hours(
            datetime!(2024-03-05 08:00:00),
            2.0,
            ExtraHoursCategory::VolunteerWork,
        )]);
        let shiftplan: Arc<[ShiftplanReportDay]> = Arc::new([
            make_shiftplan_day(2024, 10, DayOfWeek::Monday, 5.0),
            make_shiftplan_day(2024, 10, DayOfWeek::Tuesday, 5.0),
        ]);

        let result = hours_per_week(&shiftplan, &extra, &[wd], &std::collections::BTreeMap::new(), &std::collections::HashMap::new(), from, to, true).unwrap();
        let week = &result[0];
        assert!((week.volunteer_hours - 7.0).abs() < 0.01, "volunteer was {}", week.volunteer_hours);
        assert!((week.balance - 0.0).abs() < 0.01, "balance was {}", week.balance);
    }

    #[test]
    fn cap_below_expected_yields_negative_balance() {
        // Spec Req 3: cap=true, expected=5, 3h bookings
        // -> shiftplan 3, volunteer 0, balance -2
        let wd = make_work_details(5.0, true, 2024, 1, 2024, 52);
        let from = ShiftyDate::new(2024, 10, DayOfWeek::Monday).unwrap();
        let to = ShiftyDate::new(2024, 10, DayOfWeek::Sunday).unwrap();
        let extra: Arc<[ExtraHours]> = Arc::new([]);
        let shiftplan: Arc<[ShiftplanReportDay]> =
            Arc::new([make_shiftplan_day(2024, 10, DayOfWeek::Monday, 3.0)]);

        let result = hours_per_week(&shiftplan, &extra, &[wd], &std::collections::BTreeMap::new(), &std::collections::HashMap::new(), from, to, true).unwrap();
        let week = &result[0];
        assert!((week.shiftplan_hours - 3.0).abs() < 0.01, "shiftplan was {}", week.shiftplan_hours);
        assert!(week.volunteer_hours.abs() < 0.01, "volunteer was {}", week.volunteer_hours);
        assert!((week.balance - (-2.0)).abs() < 0.01, "balance was {}", week.balance);
    }

    #[test]
    fn cap_does_not_affect_extra_work() {
        // Spec Req 4: cap=true, expected=5, 5h bookings + 3h ExtraWork
        // -> overall 8, balance +3, volunteer 0
        let wd = make_work_details(5.0, true, 2024, 1, 2024, 52);
        let from = ShiftyDate::new(2024, 10, DayOfWeek::Monday).unwrap();
        let to = ShiftyDate::new(2024, 10, DayOfWeek::Sunday).unwrap();
        let extra: Arc<[ExtraHours]> = Arc::new([make_extra_hours(
            datetime!(2024-03-06 08:00:00),
            3.0,
            ExtraHoursCategory::ExtraWork,
        )]);
        let shiftplan: Arc<[ShiftplanReportDay]> =
            Arc::new([make_shiftplan_day(2024, 10, DayOfWeek::Monday, 5.0)]);

        let result = hours_per_week(&shiftplan, &extra, &[wd], &std::collections::BTreeMap::new(), &std::collections::HashMap::new(), from, to, true).unwrap();
        let week = &result[0];
        assert!((week.overall_hours - 8.0).abs() < 0.01, "overall was {}", week.overall_hours);
        assert!((week.balance - 3.0).abs() < 0.01, "balance was {}", week.balance);
        assert!(week.volunteer_hours.abs() < 0.01, "volunteer was {}", week.volunteer_hours);
    }

    #[test]
    fn no_cap_preserves_overtime() {
        // Spec Req 5: cap=false, expected=20, 25h bookings
        // -> shiftplan 25, balance +5, volunteer 0
        let wd = make_work_details(20.0, false, 2024, 1, 2024, 52);
        let from = ShiftyDate::new(2024, 10, DayOfWeek::Monday).unwrap();
        let to = ShiftyDate::new(2024, 10, DayOfWeek::Sunday).unwrap();
        let extra: Arc<[ExtraHours]> = Arc::new([]);
        let shiftplan: Arc<[ShiftplanReportDay]> = Arc::new([
            make_shiftplan_day(2024, 10, DayOfWeek::Monday, 5.0),
            make_shiftplan_day(2024, 10, DayOfWeek::Tuesday, 5.0),
            make_shiftplan_day(2024, 10, DayOfWeek::Wednesday, 5.0),
            make_shiftplan_day(2024, 10, DayOfWeek::Thursday, 5.0),
            make_shiftplan_day(2024, 10, DayOfWeek::Friday, 5.0),
        ]);

        let result = hours_per_week(&shiftplan, &extra, &[wd], &std::collections::BTreeMap::new(), &std::collections::HashMap::new(), from, to, true).unwrap();
        let week = &result[0];
        assert!((week.shiftplan_hours - 25.0).abs() < 0.01, "shiftplan was {}", week.shiftplan_hours);
        assert!((week.balance - 5.0).abs() < 0.01, "balance was {}", week.balance);
        assert!(week.volunteer_hours.abs() < 0.01, "volunteer was {}", week.volunteer_hours);
    }

    #[test]
    fn apply_weekly_cap_helper_inactive_passes_through() {
        let (shift, vol) = apply_weekly_cap(false, 25.0, 20.0);
        assert_eq!(shift, 25.0);
        assert_eq!(vol, 0.0);
    }

    #[test]
    fn apply_weekly_cap_helper_active_caps_overflow() {
        let (shift, vol) = apply_weekly_cap(true, 10.0, 5.0);
        assert_eq!(shift, 5.0);
        assert_eq!(vol, 5.0);
    }

    #[test]
    fn apply_weekly_cap_helper_active_below_expected_no_compensation() {
        let (shift, vol) = apply_weekly_cap(true, 3.0, 5.0);
        assert_eq!(shift, 3.0);
        assert_eq!(vol, 0.0);
    }
}

/// CVC-03 / D-OVERLAP-AGG = SUM: Tests fuer `committed_voluntary_for_calendar_week`.
///
/// Pinnt die SUM-Aggregations-Semantik — zwei ueberlappende aktive Rows in
/// derselben ISO-Woche werden summiert (5.0 + 5.0 -> 10.0), nicht mit `.any()`
/// oder einem anderen Bool-Reduktions-Pattern aggregiert.
#[cfg(test)]
mod test_committed_voluntary_for_calendar_week {
    use super::*;
    use shifty_utils::DayOfWeek;
    use time::macros::datetime;
    use uuid::Uuid;

    fn make_work_details_with_committed(
        committed_voluntary: f32,
        from_year: u32,
        from_week: u8,
        to_year: u32,
        to_week: u8,
    ) -> EmployeeWorkDetails {
        EmployeeWorkDetails {
            id: Uuid::new_v4(),
            sales_person_id: Uuid::new_v4(),
            expected_hours: 8.0,
            from_day_of_week: DayOfWeek::Monday,
            from_calendar_week: from_week,
            from_year,
            to_day_of_week: DayOfWeek::Sunday,
            to_calendar_week: to_week,
            to_year,
            workdays_per_week: 5,
            is_dynamic: false,
            cap_planned_hours_to_expected: false,
            committed_voluntary,
            monday: true,
            tuesday: true,
            wednesday: true,
            thursday: true,
            friday: true,
            saturday: false,
            sunday: false,
            vacation_days: 0,
            created: Some(datetime!(2026-01-01 10:00:00)),
            deleted: None,
            version: Uuid::new_v4(),
        }
    }

    /// CVC-03 / D-OVERLAP-AGG = SUM: Zwei ueberlappende aktive Rows in KW 10 /
    /// 2026 mit je committed_voluntary = 5.0 aggregieren zu 10.0.
    /// Pinnt explizit, dass NICHT `.any()` (Bool-Anti-Pattern des Cap-Flags)
    /// sondern `.map().sum()` verwendet wird.
    #[test]
    fn committed_voluntary_sum_two_overlapping_rows_in_same_week() {
        let row_a = make_work_details_with_committed(5.0, 2026, 1, 2026, 52);
        let row_b = make_work_details_with_committed(5.0, 2026, 1, 2026, 52);
        let working_hours = vec![row_a, row_b];

        let result = committed_voluntary_for_calendar_week(&working_hours, 2026, 10);
        assert!(
            (result - 10.0).abs() < f32::EPSILON,
            "5.0 + 5.0 must sum to 10.0 (got {})",
            result
        );
    }

    /// CVC-03 Single-Row: eine aktive Row mit committed_voluntary = 5.0 ergibt 5.0.
    #[test]
    fn committed_voluntary_sum_single_row() {
        let row = make_work_details_with_committed(5.0, 2026, 1, 2026, 52);
        let working_hours = vec![row];

        let result = committed_voluntary_for_calendar_week(&working_hours, 2026, 10);
        assert!(
            (result - 5.0).abs() < f32::EPSILON,
            "single row must yield 5.0 (got {})",
            result
        );
    }

    /// CVC-03 Empty: keine aktive Row in der Woche ergibt 0.0 (leere .sum()).
    #[test]
    fn committed_voluntary_sum_no_active_row_in_week_yields_zero() {
        // Row liegt in KW 1-9, KW 10 ist nicht abgedeckt.
        let row = make_work_details_with_committed(5.0, 2026, 1, 2026, 9);
        let working_hours = vec![row];

        let result = committed_voluntary_for_calendar_week(&working_hours, 2026, 10);
        assert!(
            result.abs() < f32::EPSILON,
            "no active row must yield 0.0 (got {})",
            result
        );
    }

    /// CVC-03 Empty-Slice: leeres Slice ergibt 0.0.
    #[test]
    fn committed_voluntary_sum_empty_slice_yields_zero() {
        let working_hours: Vec<EmployeeWorkDetails> = vec![];
        let result = committed_voluntary_for_calendar_week(&working_hours, 2026, 10);
        assert!(
            result.abs() < f32::EPSILON,
            "empty slice must yield 0.0 (got {})",
            result
        );
    }
}

/// Phase 64 (PSOLL-01 / D-64-06): Tests fuer
/// [`committed_voluntary_weight_for_week`].
///
/// Dies ist die EINZIGE Stelle, an der die Verteilungsentscheidung D-64-06 direkt
/// messbar ist — die Integrationstests in
/// `service_impl/src/test/reporting_planning_target.rs` messen sie nur ueber die
/// Vollwoche (`relation == 1.0`), wo alle drei Kandidaten dieselbe Zahl liefern.
#[cfg(test)]
mod test_committed_voluntary_weight_for_week {
    use super::*;
    use shifty_utils::DayOfWeek;
    use time::macros::datetime;
    use uuid::Uuid;

    /// Vorlage: `make_work_details_with_committed` des Nachbarmoduls, erweitert um
    /// `to_day_of_week` — die Randwoche ist ohne diesen Parameter nicht baubar.
    fn make_work_details(
        committed_voluntary: f32,
        from_year: u32,
        from_week: u8,
        to_year: u32,
        to_week: u8,
        to_day_of_week: DayOfWeek,
    ) -> EmployeeWorkDetails {
        EmployeeWorkDetails {
            id: Uuid::new_v4(),
            sales_person_id: Uuid::new_v4(),
            expected_hours: 40.0,
            from_day_of_week: DayOfWeek::Monday,
            from_calendar_week: from_week,
            from_year,
            to_day_of_week,
            to_calendar_week: to_week,
            to_year,
            workdays_per_week: 5,
            is_dynamic: false,
            cap_planned_hours_to_expected: false,
            committed_voluntary,
            monday: true,
            tuesday: true,
            wednesday: true,
            thursday: true,
            friday: true,
            saturday: false,
            sunday: false,
            vacation_days: 0,
            created: Some(datetime!(2026-01-01 10:00:00)),
            deleted: None,
            version: Uuid::new_v4(),
        }
    }

    /// Vollwoche innerhalb der Vertragsgrenzen: `relation == 1.0`, die Zusage geht
    /// unskaliert durch.
    ///
    /// Faengt: eine Implementierung, die die Zusage grundsaetzlich durch 7 (oder
    /// durch `workdays_per_week`) teilt — sie liefert hier 1.43 bzw. 2.0.
    #[test]
    fn committed_voluntary_weight_full_week_is_unscaled() {
        let wh = make_work_details(10.0, 2026, 1, 2026, 52, DayOfWeek::Sunday);
        let result = committed_voluntary_weight_for_week(2026, 10, &wh);
        assert!(
            (result - 10.0).abs() < 0.001,
            "D-64-06: Vollwoche => relation 1.0 => 10.0 erwartet, got {result}"
        );
    }

    /// **Der Drei-Wege-Test.** Vertrag Mo–Fr, endet Mittwoch der gemessenen Woche,
    /// Zusage 7.0 => 7.0 x 3/5 = 4.2.
    ///
    /// Die beiden Gegen-Assertions sind die Bremse gegen eine spaetere
    /// „Vereinheitlichung" mit einem der verworfenen Kandidaten.
    #[test]
    fn committed_voluntary_weight_pins_relation_scaling_d_64_06() {
        let wh = make_work_details(7.0, 2026, 1, 2026, 10, DayOfWeek::Wednesday);
        let result = committed_voluntary_weight_for_week(2026, 10, &wh);

        assert!(
            (result - 4.2).abs() < 0.001,
            "D-64-06: Randwoche (Vertrag Mo–Fr, endet Mittwoch) => 7.0 x 3/5 = 4.2 \
             erwartet, got {result}"
        );
        assert!(
            (result - 3.0).abs() > 0.001,
            "D-64-06 VERWORFEN: {result} entspricht der tages-basierten 7-Tage-\
             Verteilung (7.0 x 3/7 = 3.0) aus `committed_voluntary_prorata_for_week`. \
             Das Planungs-Soll skaliert werktags-basiert mit demselben `relation` wie \
             der bezahlte Anteil — nicht ueber Kalendertage."
        );
        assert!(
            (result - 7.0).abs() > 0.001,
            "D-64-06 VERWORFEN: {result} entspricht der unskalierten SUM aus \
             `committed_voluntary_for_calendar_week` (7.0). Das wuerde die ganze \
             Wochenzusage fuer eine Woche melden, die der Vertrag nur zu drei \
             Fuenfteln abdeckt."
        );
    }

    /// Woche vollstaendig ausserhalb der Vertragsgrenzen: `relation == 0.0`.
    /// Das ist die Null-Basis-Garantie des neuen Planungs-Soll-Gates auf
    /// Pure-fn-Ebene.
    ///
    /// Faengt: eine Implementierung, die `committed_voluntary` ungeprueft
    /// durchreicht — sie liefert hier 10.0 und wuerde fuer Wochen ausserhalb des
    /// Vertrags ein Planungs-Soll erzeugen.
    #[test]
    fn committed_voluntary_weight_outside_contract_is_zero() {
        let wh = make_work_details(10.0, 2026, 1, 2026, 9, DayOfWeek::Sunday);
        let result = committed_voluntary_weight_for_week(2026, 10, &wh);
        assert!(
            result.abs() < 0.001,
            "D-64-06: Woche ausserhalb der Vertragsgrenzen => 0.0 erwartet, got {result}"
        );
    }

    /// Zusage 0, Vollwoche => 0.0. Das ist der Grund, warum
    /// `target_reduction_scale` an beiden Konstruktionsstellen strukturell auf
    /// `1.0` faellt und die PSOLL-04-Byte-Identitaet beweisbar bleibt statt
    /// zufaellig zu sein.
    ///
    /// Faengt: eine Implementierung, die statt `committed_voluntary` versehentlich
    /// `expected_hours` skaliert — sie liefert hier 40.0.
    #[test]
    fn committed_voluntary_weight_zero_commitment_is_zero() {
        let wh = make_work_details(0.0, 2026, 1, 2026, 52, DayOfWeek::Sunday);
        let result = committed_voluntary_weight_for_week(2026, 10, &wh);
        assert!(
            result.abs() < 0.001,
            "D-64-06: Zusage 0 => 0.0 erwartet (Basis fuer die PSOLL-04-Byte-\
             Identitaet), got {result}"
        );
    }
}
