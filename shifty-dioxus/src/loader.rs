use rest_types::{
    AddPersonFacetTO, BlockTO, CreatePersonEntryTO, CreatedPersonEntryTO, ExtraHoursTO,
    GenerateInvitationRequest, InvitationResponse, PersonEntryTO, PersonFacetTO, SalesPersonTO,
    UserRole, UserTO, WeekMessageTO,
};
use std::collections::HashMap;
use std::rc::Rc;
use tracing::info;
use uuid::Uuid;

use crate::{
    api,
    base_types::ImStr,
    error::ShiftyError,
    state::{
        absence_period::{AbsencePeriod, ExtraHoursMarker},
        booking_log::BookingLog,
        employee::{Employee, ExtraHours, VoluntaryStats},
        employee_work_details::{EmployeeWorkDetails, WorkingHoursMini},
        volunteer_overview::VolunteerRow,
        feature_flag::FeatureFlag,
        sales_person_available::SalesPersonUnavailable,
        shiftplan::{Booking, BookingConflict, SalesPerson},
        slot_edit::SlotEditItem,
        text_template::TextTemplate,
        vacation_balance::VacationBalance,
        week::Week,
        weekly_overview::WeeklySummary,
        Config, Shiftplan, Slot, User, Weekday,
    },
};

pub async fn load_sales_persons(config: Config) -> Result<Rc<[SalesPerson]>, ShiftyError> {
    let sales_person_tos = api::get_sales_persons(config).await?;
    let mut sales_persons: Vec<SalesPerson> =
        sales_person_tos.iter().map(SalesPerson::from).collect();
    sales_persons.sort_by_key(|sales_person| sales_person.name.clone());
    let sales_persons: Rc<[SalesPerson]> = sales_persons.into();

    Ok(sales_persons)
}

pub async fn load_bookable_sales_persons(
    config: Config,
    shiftplan_id: Uuid,
) -> Result<Rc<[SalesPerson]>, ShiftyError> {
    let sales_person_tos = api::get_bookable_sales_persons(config, shiftplan_id).await?;
    let mut sales_persons: Vec<SalesPerson> =
        sales_person_tos.iter().map(SalesPerson::from).collect();
    sales_persons.sort_by_key(|sales_person| sales_person.name.clone());
    Ok(sales_persons.into())
}

pub async fn load_user_for_sales_person(
    config: Config,
    sales_person_id: Uuid,
) -> Result<Option<ImStr>, ShiftyError> {
    let user = api::get_user_for_sales_person(config, sales_person_id)
        .await?
        .map(|user| user.into());
    Ok(user)
}

/// Verknuepft ein bestehendes Benutzerkonto mit einer bestehenden Sales Person
/// ueber den seit Phase 61 unveraenderten Endpoint
/// `POST /sales-person/{id}/user`.
///
/// Der 409 dieses Pfades ist die Serverseite von Success Criterion 4: das Ziel
/// war beim Oeffnen des Pickers noch frei und ist es beim Absenden nicht mehr.
/// Er kommt deshalb als [`ShiftyError::Conflict`] an — unterscheidbar von jedem
/// anderen Transportfehler, damit die Oberflaeche die Konflikt-Meldung zeigen
/// und die Kandidatenliste neu laden kann, statt einen generischen Fehler zu
/// werfen. Die Ausblendung verknuepfter Ziele im Picker ist Bequemlichkeit;
/// diese Ablehnung ist die Grenze (D-61-04).
pub async fn save_user_for_sales_person(
    config: Config,
    sales_person_id: Uuid,
    user_id: ImStr,
) -> Result<(), ShiftyError> {
    match api::post_user_to_sales_person(config, sales_person_id, user_id).await {
        Ok(()) => Ok(()),
        Err(err) => Err(classify_link_error(err)),
    }
}

/// Uebersetzt die beiden fachlich bedeutsamen Statuscodes des
/// Verknuepfungs-Pfades in die Varianten, die die Oberflaeche unterscheiden
/// kann. Alles andere bleibt ein Transportfehler und landet unveraendert im
/// zentralen Fehler-Overlay.
///
/// Die Meldungstexte sind bewusst nicht leer: laeuft ein Konflikt einmal nicht
/// in eine seitenlokale Behandlung, sondern ins Overlay, soll dort etwas
/// Lesbares stehen. Uebersetzte Texte setzt die aufrufende Seite.
fn classify_link_error(err: reqwest::Error) -> ShiftyError {
    match err.status() {
        Some(reqwest::StatusCode::CONFLICT) => {
            ShiftyError::Conflict("HTTP 409: link target is already taken".to_string())
        }
        Some(reqwest::StatusCode::UNPROCESSABLE_ENTITY) => {
            ShiftyError::Validation("HTTP 422: link request rejected as invalid".to_string())
        }
        _ => ShiftyError::Reqwest(err),
    }
}

pub async fn remove_user_from_sales_person(
    config: Config,
    sales_person_id: Uuid,
) -> Result<(), ShiftyError> {
    api::delete_user_from_sales_person(config, sales_person_id).await?;
    Ok(())
}

pub async fn load_shiftplan_catalog(
    config: Config,
) -> Result<Rc<[rest_types::ShiftplanTO]>, ShiftyError> {
    let shiftplans = api::get_all_shiftplans(config).await?;
    Ok(shiftplans)
}

pub async fn load_shift_plan(
    config: Config,
    shiftplan_id: Uuid,
    week: u8,
    year: u32,
) -> Result<Shiftplan, ShiftyError> {
    let shiftplan_week = api::get_shiftplan_week(config, shiftplan_id, year, week).await?;
    let slots = shiftplan_week
        .days
        .iter()
        .flat_map(|day| day.slots.iter())
        .map(|slot| Slot {
            id: slot.slot.id,
            day_of_week: slot.slot.day_of_week.into(),
            from: slot.slot.from,
            // Phase 51 P07 (D-51-02, D-51-04, D-51-09): read the WRAPPER's
            // `effective_to`. On non-ShortDays this equals `slot.slot.to`;
            // on ShortDays with the D-51-07 stichtag gate active it's the
            // clipped end time (Fat Backend — FE renders the value as-is,
            // no clip logic in the frontend).
            to: slot.effective_to,
            min_resources: slot.slot.min_resources,
            max_paid_employees: slot.slot.max_paid_employees,
            current_paid_count: slot.current_paid_count,
            bookings: slot
                .bookings
                .iter()
                .map(|booking| Booking {
                    id: booking.booking.id,
                    sales_person_id: booking.booking.sales_person_id,
                    slot_id: booking.booking.slot_id,
                    week: booking.booking.calendar_week as u8,
                    year: booking.booking.year,
                    label: booking.sales_person.name.as_ref().into(),
                    background_color: booking.sales_person.background_color.as_ref().into(),
                    self_added: booking.self_added.unwrap_or(false),
                    created: booking.booking.created,
                    created_by: booking
                        .booking
                        .created_by
                        .as_ref()
                        .map(|s| s.to_string().into()),
                })
                .collect(),
        })
        .collect();
    tracing::info!("Slots: {:?}", &slots);
    Ok(Shiftplan { week, year, slots })
}

pub async fn load_day_aggregate(
    config: Config,
    year: u32,
    week: u8,
    day_of_week: Weekday,
) -> Result<crate::state::DayAggregate, ShiftyError> {
    use crate::state::shiftplan::DayPlanColumn;

    let day_of_week_to: rest_types::DayOfWeekTO = (&day_of_week).into();
    let aggregate = api::get_shiftplan_day(config, year, week, day_of_week_to).await?;
    let plans: Rc<[DayPlanColumn]> = aggregate
        .plans
        .iter()
        .map(|plan| DayPlanColumn {
            shiftplan_name: plan.shiftplan.name.as_ref().into(),
            shiftplan_id: plan.shiftplan.id,
            slots: plan
                .slots
                .iter()
                .map(|slot| Slot {
                    id: slot.slot.id,
                    day_of_week: slot.slot.day_of_week.into(),
                    from: slot.slot.from,
                    // Phase 51 P07 (D-51-02, D-51-04, D-51-09): read the
                    // WRAPPER's `effective_to` (see load_shift_plan above).
                    to: slot.effective_to,
                    min_resources: slot.slot.min_resources,
                    max_paid_employees: slot.slot.max_paid_employees,
                    current_paid_count: slot.current_paid_count,
                    bookings: slot
                        .bookings
                        .iter()
                        .map(|booking| Booking {
                            id: booking.booking.id,
                            sales_person_id: booking.booking.sales_person_id,
                            slot_id: booking.booking.slot_id,
                            week: booking.booking.calendar_week as u8,
                            year: booking.booking.year,
                            label: booking.sales_person.name.as_ref().into(),
                            background_color: booking.sales_person.background_color.as_ref().into(),
                            self_added: booking.self_added.unwrap_or(false),
                            created: booking.booking.created,
                            created_by: booking
                                .booking
                                .created_by
                                .as_ref()
                                .map(|s| s.to_string().into()),
                        })
                        .collect(),
                })
                .collect(),
        })
        .collect();
    Ok(crate::state::DayAggregate {
        year,
        week,
        day_of_week,
        plans,
    })
}

pub async fn load_current_sales_person(config: Config) -> Result<Option<SalesPerson>, ShiftyError> {
    let sales_person_to = api::get_current_sales_person(config).await?;
    let sales_person = sales_person_to.as_ref().map(SalesPerson::from);
    Ok(sales_person)
}

pub async fn load_sales_person(
    config: Config,
    sales_person_id: Uuid,
) -> Result<SalesPerson, ShiftyError> {
    let sales_person_to = api::get_sales_person(config, sales_person_id).await?;
    let sales_person = SalesPerson::from(&sales_person_to);
    Ok(sales_person)
}

pub async fn save_sales_person(
    config: Config,
    sales_person: SalesPerson,
) -> Result<Uuid, ShiftyError> {
    if sales_person.id.is_nil() {
        let created = api::post_sales_person(config, SalesPersonTO::from(&sales_person)).await?;
        Ok(created.id)
    } else {
        api::put_sales_person(config, SalesPersonTO::from(&sales_person)).await?;
        Ok(sales_person.id)
    }
}

/// Book a slot via the conflict-aware endpoint and return the new booking ID
/// together with any warnings. The booking is persisted immediately — the
/// caller is responsible for rolling it back (via `api::remove_booking`) if
/// the user cancels the confirm dialog (D-03/D-04).
pub async fn register_user_to_slot_with_conflict_check(
    config: Config,
    slot_id: uuid::Uuid,
    user_id: uuid::Uuid,
    week: u8,
    year: u32,
) -> Result<(uuid::Uuid, Vec<rest_types::WarningTO>), ShiftyError> {
    info!("Add booking (conflict-check)");
    let result = api::book_slot_with_conflict_check(config, user_id, slot_id, week, year).await?;
    Ok((result.booking.id, result.warnings))
}

pub async fn remove_user_from_slot(
    config: Config,
    slot_id: uuid::Uuid,
    user_id: uuid::Uuid,
    shiftplan: Shiftplan,
) -> Result<(), ShiftyError> {
    info!("Remove booking");
    let slot = shiftplan.slots.iter().find(|slot| slot.id == slot_id);
    if let Some(slot) = slot {
        let booking = slot
            .bookings
            .iter()
            .find(|booking| booking.sales_person_id == user_id);
        if let Some(booking) = booking {
            api::remove_booking(config, booking.id).await?;
        }
    }
    Ok(())
}


pub async fn load_employees(
    config: Config,
    year: u32,
    week_until: u8,
) -> Result<Rc<[Employee]>, ShiftyError> {
    let report_tos = api::get_short_reports(config, year, week_until).await?;
    Ok(report_tos.iter().map(Employee::from).collect())
}

/// D-03: Loads unpaid, non-inactive persons via GET /sales-person and returns them as
/// null-hours Employee dummies for the show_all-mode merge in employees_list.rs.
/// Only persons with is_paid=false && !inactive are included (disjoint from the paid
/// list returned by load_employees, so no deduplication is needed at the call site).
pub async fn load_unpaid_volunteer_employees(
    config: Config,
) -> Result<Rc<[Employee]>, ShiftyError> {
    let sales_person_tos = api::get_sales_persons(config).await?;
    let dummies: Rc<[Employee]> = sales_person_tos
        .iter()
        .map(SalesPerson::from)
        .filter(|sp| !sp.is_paid && !sp.inactive)
        .map(Employee::unpaid_placeholder)
        .collect();
    Ok(dummies)
}

pub async fn load_employee_details(
    config: Config,
    year: u32,
    week_until: u8,
    employee_id: uuid::Uuid,
) -> Result<Employee, ShiftyError> {
    let report = api::get_employee_reports(config, employee_id, year, week_until).await?;
    Ok(Employee::from(report.as_ref()))
}

/// Phase 54 Gap-Closure G1 (VOL-STAT-01/02, VOL-ACCT-01/02): HR-only
/// Freiwillig-Stunden-Konto mit echter Date-Range.
///
/// Ruft `GET /report/{id}/voluntary-stats?from_date=YYYY-MM-DD&to_date=YYYY-MM-DD`
/// mit einer Range abgeleitet aus (year, until_week) und maped das DTO 1:1 auf
/// `state::VoluntaryStats` (Fat Backend, Thin Client — keine FE-Arithmetik).
/// Bei Backend-Fehler wird die Row still gehalten (siehe `load_employee_data`
/// -> `unwrap_or_default()`), damit der Report weiter nutzbar bleibt.
///
/// Bei Non-HR liefert das Backend alle Felder als `None` (API-Level-Redaktion,
/// Praezedenz VAC-OFFSET-01 v1.8 — kein 403); der Row-Component nutzt den
/// Nullable-Guard als HR-Only-Sichtbarkeit — kein FE-Rollen-Check.
pub async fn load_voluntary_stats(
    config: Config,
    sales_person_id: Uuid,
    year: u32,
    until_week: u8,
) -> Result<VoluntaryStats, ShiftyError> {
    let to = api::get_voluntary_stats(config, sales_person_id, year, until_week).await?;
    Ok(VoluntaryStats::from(&to))
}

pub async fn load_extra_hours_per_year(
    config: Config,
    year: u32,
    employee_id: uuid::Uuid,
) -> Result<Rc<[ExtraHours]>, ShiftyError> {
    let mut extra_hours: Vec<ExtraHoursTO> =
        api::get_extra_hours_for_year(config, employee_id, year, 53)
            .await?
            .iter()
            .cloned()
            .collect();
    extra_hours.sort_by_key(|extra_hours| extra_hours.date_time);
    Ok(extra_hours.iter().map(ExtraHours::from).collect())
}

pub async fn load_weeks(_config: Config, year: u32) -> Result<Rc<[Week]>, ShiftyError> {
    let weeks: Rc<[Week]> = (1..=53).map(|week| Week { year, week }).collect();
    Ok(weeks)
}

pub async fn load_unavailable_sales_person_days_for_week(
    config: Config,
    sales_person_id: Uuid,
    year: u32,
    week: u8,
) -> Result<Rc<[SalesPersonUnavailable]>, ShiftyError> {
    let unavailable_days =
        api::get_unavailable_sales_person_days_for_week(config, sales_person_id, year, week)
            .await?;
    let weeks: Rc<[SalesPersonUnavailable]> = unavailable_days
        .iter()
        .map(SalesPersonUnavailable::from)
        .collect();
    Ok(weeks)
}

pub async fn create_unavailable_sales_person_day(
    config: Config,
    sales_person_id: Uuid,
    year: u32,
    week: u8,
    day: Weekday,
) -> Result<(), ShiftyError> {
    api::create_unavailable_sales_person_day(config, sales_person_id, year, week, (&day).into())
        .await?;
    Ok(())
}

pub async fn delete_unavailable_sales_person_day(
    config: Config,
    unavailable_id: Uuid,
) -> Result<(), ShiftyError> {
    api::delete_unavailable_sales_person_day(config, unavailable_id).await?;
    Ok(())
}

pub async fn load_working_hours_minified_for_week(
    config: Config,
    year: u32,
    week: u8,
    fetch_balance: bool,
) -> Result<Rc<[WorkingHoursMini]>, ShiftyError> {
    let week_reports = api::get_working_hours_for_week(config.clone(), year, week).await?;

    let balance_map: HashMap<Uuid, f32> = if fetch_balance {
        let balance_reports = api::get_balance_until_week(config, year, week).await?;
        balance_reports
            .iter()
            .map(|r| (r.sales_person.id, r.balance_hours))
            .collect()
    } else {
        HashMap::new()
    };

    Ok(week_reports
        .iter()
        .map(|report| build_working_hours_mini(report, &balance_map))
        .collect())
}

/// VOL-LIST-01: Freiwilligen-Uebersicht einer Woche.
///
/// Reicht die Backend-Zahlen unveraendert durch — keine Sortierung, keine
/// Umformung, keine Ableitung (Fat Backend, Thin Client). Die Sortierung
/// macht die Komponente, weil sie eine Anzeige-Entscheidung ist.
///
/// 403 (Nicht-Planner) ist hier KEIN Fehler, sondern der erwartete Fall fuer
/// alle ohne Planner-Rolle: die Funktion liefert dann eine leere Liste, damit
/// die Seite fuer normale Nutzer nicht in den Fehler-Store laeuft. Jeder
/// andere Fehler wird durchgereicht.
pub async fn load_volunteer_overview_for_week(
    config: Config,
    year: u32,
    week: u8,
) -> Result<Rc<[VolunteerRow]>, ShiftyError> {
    let entries = match api::get_volunteer_week_report(config, year, week).await {
        Ok(entries) => entries,
        Err(err) if err.status() == Some(reqwest::StatusCode::FORBIDDEN) => {
            return Ok([].into());
        }
        Err(err) => return Err(err.into()),
    };
    Ok(entries.iter().map(build_volunteer_row).collect())
}

/// Mappt eine Backend-Zeile auf die UI-Zeile. Reiner Durchgriff: beide Zahlen
/// und der Prozentwert kommen fertig gerechnet aus dem Backend.
pub(crate) fn build_volunteer_row(entry: &rest_types::VolunteerStatsEntryTO) -> VolunteerRow {
    let color: ImStr = if entry.sales_person.background_color.as_ref().is_empty() {
        "#cccccc".into()
    } else {
        entry.sales_person.background_color.as_ref().into()
    };
    VolunteerRow {
        sales_person_id: entry.sales_person.id,
        sales_person_name: entry.sales_person.name.as_ref().into(),
        background_color: color,
        committed_hours: entry.committed_hours,
        entered_hours: entry.entered_hours,
        fulfillment_pct: entry.fulfillment_pct,
    }
}

pub(crate) fn build_working_hours_mini(
    report: &rest_types::ShortEmployeeReportTO,
    balance_map: &HashMap<Uuid, f32>,
) -> WorkingHoursMini {
    let color: ImStr = if report.sales_person.background_color.as_ref().is_empty() {
        "#cccccc".into()
    } else {
        report
            .sales_person
            .background_color
            .to_owned()
            .as_ref()
            .into()
    };
    WorkingHoursMini {
        sales_person_id: report.sales_person.id,
        sales_person_name: report.sales_person.name.to_owned().as_ref().into(),
        expected_hours: report.expected_hours,
        // Phase 64 (PSOLL-02): 1:1 durchgereicht. Bewusst **keine** Ableitung und
        // **kein** Fallback auf ein anderes Soll-Feld — der Wert kommt fertig
        // berechnet aus dem Backend (Fat-Backend-Prinzip, vgl. den Doc-Kommentar
        // an `load_person_directory` weiter unten).
        planning_target_hours: report.planning_target_hours,
        dynamic_hours: report.dynamic_hours,
        actual_hours: report.overall_hours,
        balance_hours: balance_map
            .get(&report.sales_person.id)
            .copied()
            .unwrap_or(0.0),
        background_color: color,
    }
}

/// Phase 62 (PADM-06, Success Criterion 3): reicht das Aggregat unveraendert
/// durch. Bewusst **keine** Sortierung und **keine** Umformung — Reihenfolge und
/// Anzeigename kommen fertig aus dem Backend. Ein Nachsortieren oder ein
/// Namens-Fallback hier waere genau die Logik-Dopplung, die das
/// Fat-Backend-Prinzip dieses Projekts verbietet.
pub async fn load_person_directory(config: Config) -> Result<Rc<[PersonEntryTO]>, ShiftyError> {
    let entries = api::get_person_directory(config).await?;
    Ok(entries)
}

// ─── Personen-Detailansicht (Phase 63, PADM-02/03/04/05/07) ──────────────────
//
// Acht Wrapper um die gleichnamigen `api::`-Aufrufe. Sie reichen die Antworten
// unveraendert durch: `kind` und `display_name` kommen fertig aus dem Backend
// (PADM-06, Fat Backend). Hier wird nichts sortiert, nichts abgeleitet und
// kein Anzeigename nachgebaut.

/// `GET /person/{person_id}` (PADM-05).
///
/// Ein 404 ist hier **kein** Fehler, sondern ein Zustand: der Eintrag hat seine
/// letzte Auspraegung verloren (D-63-01) oder ist nie sichtbar gewesen. Die
/// Seite zeigt dann „Dieser Eintrag existiert nicht mehr" statt eines
/// generischen Overlays (UI-SPEC, not-found state). Deshalb `Option`, nicht
/// `Err`.
pub async fn load_person_detail(
    config: Config,
    person_id: Uuid,
) -> Result<Option<PersonEntryTO>, ShiftyError> {
    match api::get_person_detail(config, person_id).await {
        Ok(entry) => Ok(Some(entry)),
        Err(err) if err.status() == Some(reqwest::StatusCode::NOT_FOUND) => {
            info!("Person {person_id} not found — rendering the not-found state");
            Ok(None)
        }
        Err(err) => Err(err.into()),
    }
}

/// `GET /person/by-sales-person/{sales_person_id}` (PADM-04 / SC-4). Loest den
/// Eintrag nach einer Verknuepfung neu auf, weil er dabei seine `person_id`
/// gewechselt haben kann (D-61-03).
pub async fn load_person_by_sales_person(
    config: Config,
    sales_person_id: Uuid,
) -> Result<Option<PersonEntryTO>, ShiftyError> {
    match api::get_person_by_sales_person(config, sales_person_id).await {
        Ok(entry) => Ok(Some(entry)),
        Err(err) if err.status() == Some(reqwest::StatusCode::NOT_FOUND) => {
            info!("Sales person {sales_person_id} has no visible person entry");
            Ok(None)
        }
        Err(err) => Err(err.into()),
    }
}

/// `POST /person` (PADM-02 / SC-2). Gibt die `person_id` des neuen Eintrags
/// zurueck — der Dialog leitet danach in dessen Detailansicht (D-63-07).
pub async fn create_person_entry(
    config: Config,
    body: CreatePersonEntryTO,
) -> Result<CreatedPersonEntryTO, ShiftyError> {
    api::post_person_entry(config, body).await
}

/// `POST /person/{person_id}/facet` (PADM-03 / SC-3). Die Rueckgabe traegt die
/// **resultierende** `person_id`; sie kann von der uebergebenen abweichen.
pub async fn add_person_facet(
    config: Config,
    person_id: Uuid,
    body: AddPersonFacetTO,
) -> Result<CreatedPersonEntryTO, ShiftyError> {
    api::post_person_facet(config, person_id, body).await
}

/// `DELETE /person/{person_id}/facet/{facet}` (PADM-07 / SC-5). Entfernt genau
/// eine Auspraegung — es gibt keinen Weg, der beide auf einmal entfernt
/// (D-63-05).
pub async fn remove_person_facet(
    config: Config,
    person_id: Uuid,
    facet: PersonFacetTO,
) -> Result<(), ShiftyError> {
    api::delete_person_facet(config, person_id, facet).await?;
    Ok(())
}

/// `GET /person/candidates/sales-persons` (PADM-04).
pub async fn load_unlinked_sales_persons(
    config: Config,
) -> Result<Rc<[SalesPersonTO]>, ShiftyError> {
    let candidates = api::get_unlinked_sales_persons(config).await?;
    Ok(candidates)
}

/// `GET /person/candidates/users` (PADM-04).
pub async fn load_unlinked_users(config: Config) -> Result<Rc<[UserTO]>, ShiftyError> {
    let candidates = api::get_unlinked_users(config).await?;
    Ok(candidates)
}

/// `DELETE /sales-person/{id}` (D-63-06, PADM-07).
///
/// Der Backend-Pfad existiert seit Langem und ist HR-gegatet; **neu ist
/// ausschliesslich dieser Aufrufer** — bis Phase 63 kannte das Frontend nur den
/// Benutzer-Loeschpfad. Die Semantik ist ein Soft Delete: der Datensatz
/// verschwindet aus allen Listen, die Historie (Buchungen, Stunden) bleibt in
/// der Datenbank stehen.
pub async fn delete_sales_person(
    config: Config,
    sales_person_id: Uuid,
) -> Result<(), ShiftyError> {
    api::delete_sales_person(config, sales_person_id).await?;
    Ok(())
}

#[allow(dead_code)] // reason: Phase 62 loest den N+1-Ladepfad der User-Management-Seite ab; Phase 63 braucht diesen Pfad fuer den Kandidaten-Picker wieder.
pub async fn load_all_users(config: Config) -> Result<Rc<[User]>, ShiftyError> {
    let users = api::get_all_users(config).await?;
    Ok(users.iter().map(User::from).collect())
}

pub async fn load_all_roles(config: Config) -> Result<Rc<[ImStr]>, ShiftyError> {
    let roles = api::get_all_roles(config).await?;
    Ok(roles.iter().map(|role| role.name.clone().into()).collect())
}

pub async fn load_roles_from_user(
    config: Config,
    user_id: ImStr,
) -> Result<Rc<[ImStr]>, ShiftyError> {
    let roles = api::get_roles_from_user(config, user_id).await?;
    Ok(roles.iter().map(|role| role.name.clone().into()).collect())
}

pub async fn add_user_to_role(
    config: Config,
    user_id: ImStr,
    role: ImStr,
) -> Result<(), ShiftyError> {
    api::add_role_to_user(
        config,
        UserRole {
            user: user_id.to_string(),
            role: role.to_string(),
        },
    )
    .await?;
    Ok(())
}

pub async fn remove_user_from_role(
    config: Config,
    user_id: ImStr,
    role: ImStr,
) -> Result<(), ShiftyError> {
    api::remove_role_from_user(
        config,
        UserRole {
            user: user_id.to_string(),
            role: role.to_string(),
        },
    )
    .await?;
    Ok(())
}

// `add_user` und `delete_user` sind mit Phase 63 entfallen — siehe die
// Begruendung an derselben Stelle in `api.rs`.

pub async fn load_bookings_conflicts_for_week(
    config: Config,
    year: u32,
    week: u8,
) -> Result<Rc<[BookingConflict]>, ShiftyError> {
    Ok(api::get_booking_conflicts_for_week(config, year, week)
        .await?
        .iter()
        .map(BookingConflict::from)
        .collect())
}

pub async fn load_booking_log(
    config: Config,
    year: u32,
    week: u8,
) -> Result<Rc<[BookingLog]>, ShiftyError> {
    Ok(api::get_booking_log(config, year, week)
        .await?
        .iter()
        .map(BookingLog::from)
        .collect())
}

pub async fn load_weekly_summary_for_year(
    config: Config,
    year: u32,
) -> Result<Rc<[WeeklySummary]>, ShiftyError> {
    let extra_hours_to = api::get_weekly_overview(config, year).await?;
    let mut extra_hours_to: Vec<WeeklySummary> =
        extra_hours_to.iter().map(WeeklySummary::from).collect();
    extra_hours_to.sort_by_key(|extra_hours| (extra_hours.year, extra_hours.week));

    Ok(extra_hours_to.into())
}

pub async fn load_summary_for_week(
    config: Config,
    year: u32,
    week: u8,
) -> Result<WeeklySummary, ShiftyError> {
    let yearly_summaries = api::get_weekly_overview(config, year).await?;
    if let Some(summary) = yearly_summaries.iter().find(|s| s.week == week) {
        Ok(WeeklySummary::from(summary))
    } else {
        // If no summary found for the specific week, create a default one
        Ok(WeeklySummary {
            year,
            week,
            available_hours: 0.0,
            required_hours: 0.0,
            paid_hours: 0.0,
            volunteer_hours: 0.0,
            committed_voluntary_hours: 0.0,
            monday_available_hours: 0.0,
            tuesday_available_hours: 0.0,
            wednesday_available_hours: 0.0,
            thursday_available_hours: 0.0,
            friday_available_hours: 0.0,
            saturday_available_hours: 0.0,
            sunday_available_hours: 0.0,
            sales_person_absences: Vec::new(),
        })
    }
}

pub async fn load_employee_work_details(
    config: Config,
    employee_id: Uuid,
) -> Result<Rc<[EmployeeWorkDetails]>, ShiftyError> {
    let mut employee_work_details_to: Vec<EmployeeWorkDetails> =
        api::get_employee_work_details_for_sales_person(config, employee_id)
            .await?
            .iter()
            .flat_map(EmployeeWorkDetails::try_from)
            .collect();
    employee_work_details_to.sort_by_key(|details| details.from);
    Ok(employee_work_details_to.into())
}

pub async fn save_new_employee_work_details(
    config: Config,
    employee_work_details: EmployeeWorkDetails,
) -> Result<(), ShiftyError> {
    api::post_employee_work_details(config, (&employee_work_details).try_into()?).await?;
    Ok(())
}

pub async fn update_employee_work_details(
    config: Config,
    employee_work_details: EmployeeWorkDetails,
) -> Result<(), ShiftyError> {
    api::put_employee_work_details(config, (&employee_work_details).try_into()?).await?;
    Ok(())
}

pub async fn load_slot(config: Config, slot_id: Uuid) -> Result<SlotEditItem, ShiftyError> {
    let slot_to = api::get_slot(config, slot_id).await?;
    Ok((&slot_to).into())
}

pub async fn save_slot(
    config: Config,
    slot: Rc<SlotEditItem>,
    year: u32,
    week: u8,
) -> Result<(), ShiftyError> {
    api::update_slot(config, slot.as_ref().into(), year, week).await?;
    Ok(())
}

pub async fn save_slot_single_week(
    config: Config,
    slot: Rc<SlotEditItem>,
    year: u32,
    week: u8,
) -> Result<(), ShiftyError> {
    api::update_slot_single_week(config, slot.as_ref().into(), year, week).await?;
    Ok(())
}

pub async fn create_slot(config: Config, slot: Rc<SlotEditItem>) -> Result<bool, ShiftyError> {
    Ok(api::post_slot(config, slot.as_ref().into()).await?)
}

pub async fn load_week_message(
    config: Config,
    year: u32,
    week: u8,
) -> Result<Option<String>, ShiftyError> {
    match api::get_week_message(config, year, week).await? {
        Some(week_message) => Ok(Some(week_message.message.to_string())),
        None => Ok(None),
    }
}

pub async fn save_week_message(
    config: Config,
    year: u32,
    week: u8,
    message: String,
) -> Result<(), ShiftyError> {
    // First check if a week message already exists
    match api::get_week_message(config.clone(), year, week).await? {
        Some(existing_message) => {
            // Update existing message using PUT
            let week_message = WeekMessageTO {
                id: existing_message.id,
                year,
                calendar_week: week,
                message: message.into(),
                created: existing_message.created,
                deleted: None,
                version: existing_message.version,
            };
            api::put_week_message(config, week_message).await?;
        }
        None => {
            // Create new message using POST
            let week_message = WeekMessageTO {
                id: uuid::Uuid::nil(),
                year,
                calendar_week: week,
                message: message.into(),
                created: None,
                deleted: None,
                version: uuid::Uuid::nil(),
            };
            api::post_week_message(config, week_message).await?;
        }
    }
    Ok(())
}

// `load_sales_person_by_user` ist mit Phase 63 entfallen — siehe die
// Begruendung an derselben Stelle in `api.rs`.

pub async fn load_text_templates(config: Config) -> Result<Rc<[TextTemplate]>, ShiftyError> {
    let template_tos = api::get_text_templates(config).await?;
    let templates: Vec<TextTemplate> = template_tos.iter().map(TextTemplate::from).collect();
    Ok(templates.into())
}

pub async fn load_text_templates_by_type(
    config: Config,
    template_type: &str,
) -> Result<Rc<[TextTemplate]>, ShiftyError> {
    let template_tos = api::get_text_templates_by_type(config, template_type).await?;
    let templates: Vec<TextTemplate> = template_tos.iter().map(TextTemplate::from).collect();
    Ok(templates.into())
}

pub async fn save_text_template(
    config: Config,
    template: &TextTemplate,
) -> Result<TextTemplate, ShiftyError> {
    let request = template.to_create_request();
    let result_to = api::create_text_template(config, request).await?;
    Ok(TextTemplate::from(&result_to))
}

pub async fn update_text_template(
    config: Config,
    template_id: Uuid,
    template: &TextTemplate,
) -> Result<TextTemplate, ShiftyError> {
    let request = template.to_update_request();
    let result_to = api::update_text_template(config, template_id, request).await?;
    Ok(TextTemplate::from(&result_to))
}

pub async fn delete_text_template(config: Config, template_id: Uuid) -> Result<(), ShiftyError> {
    api::delete_text_template(config, template_id).await?;
    Ok(())
}

pub async fn generate_custom_report(
    config: Config,
    billing_period_id: Uuid,
    template_id: Uuid,
) -> Result<String, ShiftyError> {
    let report = api::generate_custom_report(config, billing_period_id, template_id).await?;
    Ok(report)
}

pub async fn generate_block_report(
    config: Config,
    template_id: Uuid,
) -> Result<String, ShiftyError> {
    let report = api::generate_block_report(config, template_id).await?;
    Ok(report)
}

fn fix_invitation_link(
    mut invitation: InvitationResponse,
    backend_url: &str,
) -> InvitationResponse {
    invitation.invitation_link = format!("{}/auth/invitation/{}", backend_url, invitation.token);
    invitation
}

pub async fn generate_invitation(
    config: Config,
    username: ImStr,
    expiration_hours: Option<i64>,
) -> Result<InvitationResponse, ShiftyError> {
    let request = GenerateInvitationRequest {
        username: username.to_string(),
        expiration_hours,
    };
    let invitation = api::generate_invitation(config.clone(), request).await?;
    let fixed_invitation = fix_invitation_link(invitation, &config.backend);
    Ok(fixed_invitation)
}

pub async fn load_user_invitations(
    config: Config,
    username: ImStr,
) -> Result<Rc<[InvitationResponse]>, ShiftyError> {
    let invitations = api::list_user_invitations(config.clone(), username).await?;
    let fixed_invitations: Vec<InvitationResponse> = invitations
        .iter()
        .map(|inv| fix_invitation_link(inv.clone(), &config.backend))
        .collect();
    Ok(fixed_invitations.into())
}

pub async fn revoke_invitation(config: Config, invitation_id: Uuid) -> Result<(), ShiftyError> {
    api::revoke_invitation(config, invitation_id).await?;
    Ok(())
}

pub async fn revoke_invitation_session(
    config: Config,
    invitation_id: Uuid,
) -> Result<(), ShiftyError> {
    api::revoke_session_for_invitation(config, invitation_id).await?;
    Ok(())
}

pub async fn load_blocks(
    config: Config,
    from_year: u32,
    from_week: u8,
    to_year: u32,
    to_week: u8,
) -> Result<Rc<[BlockTO]>, ShiftyError> {
    let blocks = api::get_blocks(config, from_year, from_week, to_year, to_week).await?;
    Ok(blocks)
}

// ─────────────────────────────────────────────────────────────────────────
// AbsencePeriod + VacationBalance loaders (Phase 8 Wave 4)
//
// `load_absence_periods_all` joins the SalesPerson list to fill in the
// `person_name` and `background_color` side-fields on `AbsencePeriod` —
// the HR-facing list renders one row per absence with the employee name
// and color chip. The per-sales-person variant skips the join because
// the page already knows whose absences it is rendering (Self-view).
// ─────────────────────────────────────────────────────────────────────────

pub async fn load_absence_periods_all(
    config: Config,
    sales_persons: Rc<[SalesPerson]>,
) -> Result<(Rc<[AbsencePeriod]>, Rc<[ExtraHoursMarker]>), ShiftyError> {
    let wrapper = api::list_absence_periods(config).await?;
    let absences: Rc<[AbsencePeriod]> = wrapper
        .absence_periods
        .iter()
        .map(|to| to.into())
        .map(|absence: AbsencePeriod| {
            if let Some(sp) = sales_persons
                .iter()
                .find(|sp| sp.id == absence.sales_person_id)
            {
                AbsencePeriod {
                    person_name: sp.name.as_ref().into(),
                    background_color: sp.background_color.as_ref().into(),
                    ..absence
                }
            } else {
                absence
            }
        })
        .collect();
    // Marker tragen person_name bereits vom Backend — hier nur konvertieren.
    // Falls der Name leer ist, versuchen wir einen SalesPerson-Join als Fallback.
    let markers: Rc<[ExtraHoursMarker]> = wrapper
        .hourly_markers
        .iter()
        .map(|t| {
            let mut marker = ExtraHoursMarker::from(t);
            if marker.person_name.is_empty() {
                if let Some(sp) = sales_persons
                    .iter()
                    .find(|sp| sp.id == marker.sales_person_id)
                {
                    marker.person_name = sp.name.as_ref().into();
                }
            }
            marker
        })
        .collect();
    Ok((absences, markers))
}

pub async fn load_absence_periods_by_sales_person(
    config: Config,
    sales_person_id: Uuid,
) -> Result<(Rc<[AbsencePeriod]>, Rc<[ExtraHoursMarker]>), ShiftyError> {
    let wrapper =
        api::list_absence_periods_by_sales_person(config, sales_person_id).await?;
    // Self-view: kein person_name-Join nötig — Marker tragen person_name vom Backend.
    let absences: Rc<[AbsencePeriod]> = wrapper
        .absence_periods
        .iter()
        .map(AbsencePeriod::from)
        .collect();
    let markers: Rc<[ExtraHoursMarker]> =
        wrapper.hourly_markers.iter().map(ExtraHoursMarker::from).collect();
    Ok((absences, markers))
}

pub async fn load_vacation_balance(
    config: Config,
    sales_person_id: Uuid,
    year: u32,
) -> Result<VacationBalance, ShiftyError> {
    let to = api::get_vacation_balance(config, sales_person_id, year).await?;
    Ok((&to).into())
}

pub async fn load_team_vacation(
    config: Config,
    year: u32,
) -> Result<Rc<[VacationBalance]>, ShiftyError> {
    let tos = api::get_team_vacation_balance(config, year).await?;
    Ok(tos.iter().map(VacationBalance::from).collect())
}

/// Phase 28 (VAC-OFFSET-01, D-28-07/D-28-09): persist the signed per-(person,
/// year) vacation-entitlement offset via the HR-gated endpoint. HR enforcement
/// is server-side; the caller re-loads the balance afterwards so the effective
/// value re-computes from the backend.
pub async fn save_vacation_entitlement_offset(
    config: Config,
    sales_person_id: Uuid,
    year: u32,
    offset_days: i32,
) -> Result<(), ShiftyError> {
    api::save_vacation_entitlement_offset(config, sales_person_id, year, offset_days).await
}

// ─────────────────────────────────────────────────────────────────────────
// Feature-Flag loader (Phase 8 Plan 08-07 Gap-Closure, Task 3)
//
// Backend `GET /feature-flag/{key}` liefert auch für unbekannte Keys
// `enabled: false` (fail-safe). Der Loader maps das auf den Frontend
// `FeatureFlag`-Mirror; `service::feature_flag::feature_flag_service`
// hängt die `enabled`-Werte für bekannte Keys in `FEATURE_FLAGS_STORE` rein.
// ─────────────────────────────────────────────────────────────────────────

// Phase 8.6 D-02: konservierte Loader-Funktion des generischen Flag-
// Mechanismus; nach dem Cutover-Abriss aktuell ohne Aufrufer.
#[allow(dead_code)]
pub async fn load_feature_flag(
    config: Config,
    key: &str,
) -> Result<FeatureFlag, ShiftyError> {
    let to = api::get_feature_flag(config, key).await?;
    Ok((&to).into())
}

// ─── Toggle loaders (Phase 24 D-24-06) ──────────────────────────────────────

/// Flip a toggle by name (enabled=true → PUT /enable, false → PUT /disable).
pub async fn set_toggle(
    config: Config,
    name: &str,
    enabled: bool,
) -> Result<(), ShiftyError> {
    api::set_toggle(config, name, enabled).await?;
    Ok(())
}

/// Read the current enabled state of a toggle by name.
pub async fn get_toggle_enabled(config: Config, name: &str) -> Result<bool, ShiftyError> {
    let enabled = api::get_toggle_enabled(config, name).await?;
    Ok(enabled)
}

// ─── Holiday auto-credit cutoff loaders (Phase 25 D-25-06) ───────────────────

/// Fetch the current holiday auto-credit cutoff date.
/// Returns Ok(None) when no date is set (automation disabled).
pub async fn get_holiday_cutoff_date(config: Config) -> Result<Option<String>, ShiftyError> {
    Ok(api::get_toggle_value(config, "holiday_auto_credit").await?)
}

/// Set (Some) or clear (None) the holiday auto-credit cutoff date.
/// Passing None calls DELETE, passing Some calls PUT with the ISO date string.
pub async fn set_holiday_cutoff_date(
    config: Config,
    value: Option<&str>,
) -> Result<(), ShiftyError> {
    match value {
        Some(v) => api::set_toggle_value(config, "holiday_auto_credit", v).await?,
        None => api::clear_toggle_value(config, "holiday_auto_credit").await?,
    }
    Ok(())
}

// ─── Short-day slot-clipping activation-date loaders (Phase 51 D-51-07 / SHC-06) ─
//
// Toggle name mirrors `service_impl::shortday_gate::TOGGLE_NAME`. The row is
// seeded (INSERT OR IGNORE, value NULL) by migration
// `20260704000001_seed-shortday-slot-clipping-toggle.sql` (P02), so the first
// PUT here becomes an `UPDATE toggle SET value = ? WHERE name = ?` on the
// backend — no create-if-missing path in the FE.

/// Fetch the current short-day slot-clipping activation date.
/// Returns Ok(None) when no date is set (Legacy: clipping disabled).
pub async fn get_shortday_clipping_active_from(
    config: Config,
) -> Result<Option<String>, ShiftyError> {
    Ok(api::get_toggle_value(config, "shortday_slot_clipping_active_from").await?)
}

/// Set (Some) or clear (None) the short-day slot-clipping activation date.
/// Passing None calls DELETE (clipping disabled), passing Some calls PUT with
/// the ISO date string (clipping active from that date onward, inclusive).
pub async fn set_shortday_clipping_active_from(
    config: Config,
    value: Option<&str>,
) -> Result<(), ShiftyError> {
    match value {
        Some(v) => {
            api::set_toggle_value(config, "shortday_slot_clipping_active_from", v).await?
        }
        None => api::clear_toggle_value(config, "shortday_slot_clipping_active_from").await?,
    }
    Ok(())
}

// ─── PDF-Export loaders (Phase 48-05 EXP-02 / EXP-03) ────────────────────────

/// Loads the PDF-Export config from the backend and translates it into the
/// UI form representation (token_input starts empty, per T-48-02 masking).
pub async fn get_pdf_export_config(
    config: Config,
) -> Result<crate::state::pdf_export_config::PdfExportForm, ShiftyError> {
    let response = api::get_pdf_export_config(&config).await?;
    Ok(crate::state::pdf_export_config::pdf_export_form_from_response(&response))
}

/// Persists the UI form via PUT and returns the reloaded form (token_input
/// leer, weil der Response den Token IMMER maskiert — Save-Then-Reload).
pub async fn save_pdf_export_config(
    config: Config,
    form: crate::state::pdf_export_config::PdfExportForm,
) -> Result<crate::state::pdf_export_config::PdfExportForm, ShiftyError> {
    let body = crate::state::pdf_export_config::pdf_export_form_to_put_body(&form);
    let response = api::put_pdf_export_config(&config, body).await?;
    Ok(crate::state::pdf_export_config::pdf_export_form_from_response(&response))
}

/// Thin wrapper around `api::trigger_pdf_export` — POST /pdf-export-config/trigger
/// erwartet **204 No Content**.
pub async fn trigger_pdf_export_now(config: Config) -> Result<(), ShiftyError> {
    api::trigger_pdf_export(&config).await
}

// ─── Rebooking-Reconciliation loaders (Phase 55, REB-MANUAL / HR-ALERT) ──────
//
// Delegieren an die `api::post_rebooking_*`-Clients und mappen die Response
// ueber die thin State-Mapper (`state::rebooking`). Fat Backend, Thin Client:
// alle IST/DANN/proposed-Werte kommen backend-fertig; hier kein Rechnen.
//
// `open_rebooking_suggestion` ist ein POST-Claim (Modell B) — es erzeugt den
// pending-Batch und liefert die `RebookingSuggestion` zurueck. Bei 409 reicht
// der Fehler durch (die Seite refetcht die Overview).

/// F3: manuelle Umbuchung anlegen. Bei belegtem Slot surft 409 als
/// `ShiftyError::Conflict` durch — das Manual-Modal bleibt offen (D-55-05).
pub async fn submit_manual_rebooking(
    config: Config,
    sales_person_id: Uuid,
    direction: crate::state::rebooking::RebookingDirection,
    hours: f32,
    iso_year: u32,
    iso_week: u8,
) -> Result<(), ShiftyError> {
    let body = rest_types::rebooking::ManualRebookingRequestTO {
        sales_person_id,
        direction: direction.into(),
        hours,
        iso_year,
        iso_week,
    };
    api::post_rebooking_manual(config, body).await
}

/// F5-Modell-B: Suggestion claimen (POST, kein GET). Erzeugt/oeffnet den
/// pending-Batch und liefert die backend-berechnete IST/DANN-Vorschau. Bei
/// bereits entschiedenem Slot surft 409 durch.
pub async fn open_rebooking_suggestion(
    config: Config,
    sales_person_id: Uuid,
    iso_year: u32,
    iso_week: u8,
) -> Result<crate::state::rebooking::RebookingSuggestion, ShiftyError> {
    let body = rest_types::rebooking::RebookingSuggestRequestTO {
        sales_person_id,
        iso_year,
        iso_week,
    };
    let to = api::post_rebooking_suggestion(config, body).await?;
    Ok(crate::state::rebooking::RebookingSuggestion::from(&to))
}

/// F5: Vorschlag bestaetigen — buchet das -N/+N-Pair mit den `proposed_hours`.
/// Bei verlorenem Race surft 409 durch (inline generischer Fehler + refetch).
pub async fn approve_rebooking_suggestion(
    config: Config,
    batch_id: Uuid,
    hours: f32,
) -> Result<(), ShiftyError> {
    api::post_rebooking_approve(config, batch_id, hours).await
}

/// F5: Vorschlag ablehnen — transitioniert den Batch auf `Rejected` (Audit,
/// kein Undo, D-55-04).
pub async fn reject_rebooking_suggestion(
    config: Config,
    batch_id: Uuid,
) -> Result<(), ShiftyError> {
    api::post_rebooking_reject(config, batch_id).await
}

// ─── F4 Automatische-Freiwilligen-Umbuchung: Stichtag + Backfill (Phase 56-05) ─
//
// Der Stichtag (`voluntary_rebooking_auto_active_from`) wird ueber den generischen
// Toggle-Value-Endpunkt gepflegt — analog zu `shortday_slot_clipping_active_from`
// (Card 2b). Der Toggle-Name MUSS byte-genau
// `service_impl::voluntary_rebooking_gate::TOGGLE_NAME` entsprechen; er lebt hier
// an genau einer Stelle.
//
// Der Backfill delegiert an `api::post_rebooking_backfill` und liefert die
// backend-berechnete `BackfillPreviewTO` unveraendert zurueck (Fat Backend, Thin
// Client — kein FE-Rechnen).

/// Toggle-Name des F4-Stichtags. Spiegelt
/// `service_impl::voluntary_rebooking_gate::TOGGLE_NAME`
/// (`voluntary_rebooking_auto_active_from`).
const VOLUNTARY_REBOOKING_ACTIVE_FROM_TOGGLE: &str = "voluntary_rebooking_auto_active_from";

/// Fetch the current voluntary-rebooking auto-activation date (Stichtag).
/// Returns Ok(None) when no date is set (Rollout-Default: feature off).
pub async fn get_voluntary_rebooking_active_from(
    config: Config,
) -> Result<Option<String>, ShiftyError> {
    Ok(api::get_toggle_value(config, VOLUNTARY_REBOOKING_ACTIVE_FROM_TOGGLE).await?)
}

/// Set (Some) or clear (None) the voluntary-rebooking auto-activation date.
/// Passing None calls DELETE (feature off), passing Some calls PUT with the ISO
/// date string (auto-rebooking active from that date onward, inclusive).
pub async fn set_voluntary_rebooking_active_from(
    config: Config,
    value: Option<&str>,
) -> Result<(), ShiftyError> {
    match value {
        Some(v) => {
            api::set_toggle_value(config, VOLUNTARY_REBOOKING_ACTIVE_FROM_TOGGLE, v).await?
        }
        None => api::clear_toggle_value(config, VOLUNTARY_REBOOKING_ACTIVE_FROM_TOGGLE).await?,
    }
    Ok(())
}

/// F4-Backfill (REB-AUTO-04): fuehrt einen Dry-Run (`dry_run=true`, kein Write)
/// oder Apply (`dry_run=false`, persistiert Batches) aus und liefert die
/// backend-berechnete Vorschau. `from` ist eine ISO-Woche (`YYYY-Www`). Reines
/// Durchreichen — kein FE-Rechnen (Fat Backend, Thin Client).
pub async fn trigger_rebooking_backfill(
    config: Config,
    from: &str,
    dry_run: bool,
) -> Result<rest_types::rebooking::BackfillPreviewTO, ShiftyError> {
    Ok(api::post_rebooking_backfill(&config, from, dry_run).await?)
}

#[cfg(test)]
mod working_hours_mini_loader_tests {
    use super::*;
    use rest_types::{SalesPersonTO, ShortEmployeeReportTO};
    use std::sync::Arc;

    fn make_report(id: Uuid, color: &str) -> ShortEmployeeReportTO {
        ShortEmployeeReportTO {
            sales_person: SalesPersonTO {
                id,
                name: Arc::<str>::from("Alex"),
                background_color: Arc::<str>::from(color),
                is_paid: Some(true),
                inactive: false,
                deleted: None,
                version: Uuid::nil(),
            },
            balance_hours: 0.0,
            expected_hours: 8.0,
            planning_target_hours: 8.0,
            dynamic_hours: 8.0,
            overall_hours: 5.0,
            volunteer_hours: 0.0,
            has_pending_rebooking: false,
            pending_rebooking_id: None,
        }
    }

    #[test]
    fn working_hours_mini_loader_populates_color_from_sales_person() {
        let id = Uuid::from_u128(42);
        let report = make_report(id, "#dbe0ff");
        let mini = build_working_hours_mini(&report, &HashMap::new());
        assert_eq!(mini.background_color.as_str(), "#dbe0ff");
        assert_eq!(mini.sales_person_id, id);
    }

    #[test]
    fn working_hours_mini_loader_falls_back_to_gray_when_color_empty() {
        let report = make_report(Uuid::from_u128(1), "");
        let mini = build_working_hours_mini(&report, &HashMap::new());
        assert_eq!(mini.background_color.as_str(), "#cccccc");
    }

    #[test]
    fn working_hours_mini_loader_uses_balance_when_present() {
        let id = Uuid::from_u128(7);
        let report = make_report(id, "#fff");
        let mut balance = HashMap::new();
        balance.insert(id, -2.5);
        let mini = build_working_hours_mini(&report, &balance);
        assert_eq!(mini.balance_hours, -2.5);
    }

    #[test]
    fn working_hours_mini_loader_zero_balance_when_missing() {
        let report = make_report(Uuid::from_u128(7), "#fff");
        let mini = build_working_hours_mini(&report, &HashMap::new());
        assert_eq!(mini.balance_hours, 0.0);
    }
}
