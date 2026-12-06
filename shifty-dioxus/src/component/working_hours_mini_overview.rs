use std::rc::Rc;

use dioxus::prelude::*;
use uuid::Uuid;

use crate::base_types::format_hours;
use crate::i18n::Key;
use crate::service::i18n::I18N;
use crate::service::ui_prefs::WorkingHoursLayout;
use crate::state::employee_work_details::WorkingHoursMini;
use crate::state::volunteer_overview::VolunteerRow;

#[derive(PartialEq, Clone, Props)]
pub struct WorkingHoursMiniOverviewProps {
    pub working_hours: Rc<[WorkingHoursMini]>,
    #[props(!optional)]
    pub selected_sales_person_id: Option<Uuid>,
    #[props(default = false)]
    pub show_balance: bool,
    #[props(default = WorkingHoursLayout::Cards)]
    pub layout: WorkingHoursLayout,

    /// VOL-LIST-01 (User-Entscheid 2026-12-01): die Freiwilligen stehen in
    /// DERSELBEN Tabelle wie die bezahlten Mitarbeitenden — diese oben, die
    /// Freiwilligen darunter —, nicht in einer zweiten Tabelle daneben.
    ///
    /// Leer bedeutet: kein Planner (das Backend antwortet Nicht-Plannern mit
    /// 403 und `loader::load_volunteer_overview_for_week` macht daraus eine
    /// leere Liste) ODER keine aktiven Freiwilligen. In beiden Faellen
    /// entfaellt der gesamte Abschnitt inklusive Zwischenueberschrift: fuer
    /// Nicht-Planner darf nicht einmal erkennbar sein, dass es ihn gibt.
    /// Deshalb gibt es hier bewusst KEINEN Rollen-Check (Fat Backend, Thin
    /// Client).
    #[props(default)]
    pub volunteer_rows: Rc<[VolunteerRow]>,

    pub on_dbl_click: EventHandler<Uuid>,
}

/// Returns the percent-of-target for the progress bar, capped at 100.
pub(crate) fn progress_bar_percent(actual: f32, target: f32) -> f32 {
    if target <= 0.0 {
        return 0.0;
    }
    let pct = actual / target * 100.0;
    pct.clamp(0.0, 100.0)
}

/// Returns the token class string for the progress-bar fill segment.
pub(crate) fn progress_bar_class(actual: f32, target: f32) -> &'static str {
    if actual < target {
        "bg-warn"
    } else {
        "bg-good"
    }
}

/// Returns the token class for the hours-line text color.
pub(crate) fn hours_text_class(actual: f32, target: f32) -> &'static str {
    if actual < target {
        "text-warn"
    } else {
        "text-good"
    }
}

/// Formats the difference `actual - target` as a signed string with one decimal
/// and an `h` suffix. Non-negative values are prefixed with `+`.
pub(crate) fn signed_hours_diff(actual: f32, target: f32) -> String {
    let diff = actual - target;
    let body = format_hours(diff, 1);
    if body.starts_with('-') || body.starts_with('+') {
        format!("{body}h")
    } else {
        format!("+{body}h")
    }
}

/// VOL-LIST-01: Sortier-Schluessel einer Freiwilligen-Zeile — Erfuellungsgrad
/// AUFSTEIGEND, Zeilen ohne Zusage zuletzt.
///
/// Die aufsteigende Sortierung ist der Kern des Abschnitts: der Zweck ist
/// sichtbar zu machen, wer seine Zusage nicht traegt. Eine Namenssortierung
/// (wie bei den bezahlten Zeilen) wuerde genau die Faelle verstecken, um die
/// es geht.
///
/// "Ohne Zusage zuletzt": wer keine Zusage hinterlegt hat oder die ganze Woche
/// abwesend ist, kann seine Zusage nicht verfehlen. Oben einsortiert waere die
/// Person als schlechtester Fall dargestellt, obwohl ueber sie gar keine
/// Aussage moeglich ist.
///
/// Rueckgabe ist ein Tupel, weil `false < true` gilt — Zeilen mit Zusage
/// kommen damit zuerst.
pub(crate) fn volunteer_sort_key(row: &VolunteerRow) -> (bool, f32) {
    match row.fulfillment_pct {
        Some(pct) => (false, pct),
        None => (true, 0.0),
    }
}

/// Sortiert die Freiwilligen-Zeilen fuer die Anzeige. Bei gleichem
/// Erfuellungsgrad entscheidet der Name, damit die Reihenfolge zwischen zwei
/// Renderings nicht springt.
pub(crate) fn sorted_volunteer_rows(rows: &[VolunteerRow]) -> Vec<VolunteerRow> {
    let mut out: Vec<VolunteerRow> = rows.to_vec();
    out.sort_by(|a, b| {
        let (a_none, a_pct) = volunteer_sort_key(a);
        let (b_none, b_pct) = volunteer_sort_key(b);
        a_none
            .cmp(&b_none)
            .then(
                a_pct
                    .partial_cmp(&b_pct)
                    .unwrap_or(std::cmp::Ordering::Equal),
            )
            .then_with(|| a.sales_person_name.cmp(&b.sales_person_name))
    });
    out
}

/// Die in der Tabelle sichtbaren Freiwilligen-Zeilen: nur Personen mit einer
/// Zusage > 0, danach sortiert wie `sorted_volunteer_rows`.
///
/// VOL-LIST-03 (User-Wunsch Integrationsumgebung): Die Route liefert ALLE
/// aktiven, unbezahlten Personen — auch solche, die nie eine freiwillige
/// Zusage hinterlegt haben. In der Planung sind das reine Leerzeilen, die die
/// Tabelle unter dem Schichtplan aufblaehen. Gefiltert wird auf der Anzeige-
/// Seite und nicht in der Route, weil `GET /report/volunteers/week/...` die
/// vollstaendige Gegenmenge zur bezahlten Tabelle beschreibt; ein serverseitiger
/// Filter wuerde diese Zusage der API still aufkuendigen.
///
/// Dasselbe Epsilon wie im Service (`get_volunteer_stats_for_all`), damit
/// Filter und `fulfillment_pct` nicht an verschiedenen Schwellen entscheiden:
/// unterhalb davon ist `fulfillment_pct` ohnehin `None`.
pub(crate) fn visible_volunteer_rows(rows: &[VolunteerRow]) -> Vec<VolunteerRow> {
    let pledged: Vec<VolunteerRow> = rows
        .iter()
        .filter(|row| row.committed_hours.abs() >= 1e-6)
        .cloned()
        .collect();
    sorted_volunteer_rows(&pledged)
}

/// Anzeigetext des Erfuellungsgrads in der Auslastungs-Spalte. Ohne Zusage ein
/// Strich statt "0 %" — "0 %" waere eine Aussage, die die Daten nicht tragen.
pub(crate) fn volunteer_pct_text(pct: Option<f32>) -> String {
    match pct {
        Some(pct) => format!("{}%", pct.round() as i32),
        None => "–".to_string(),
    }
}

#[component]
pub fn WorkingHoursMiniOverview(props: WorkingHoursMiniOverviewProps) -> Element {
    let mut working_hours: Vec<WorkingHoursMini> = props.working_hours.iter().cloned().collect();
    working_hours.sort_by(|a, b| a.sales_person_name.cmp(&b.sales_person_name));
    // Die Freiwilligen werden NICHT nach Namen sortiert, sondern nach
    // Erfuellungsgrad aufsteigend — siehe `volunteer_sort_key`. Zeilen ohne
    // Zusage fallen vorher heraus, siehe `visible_volunteer_rows`. Die
    // Summenzeile der Tabelle rechnet ueber dieselbe gefilterte Liste, sonst
    // wuerde sie Stunden ausweisen, zu denen keine Zeile sichtbar ist.
    let volunteer_rows = visible_volunteer_rows(&props.volunteer_rows);

    match props.layout {
        WorkingHoursLayout::Cards => rsx! {
            CardsLayout {
                rows: working_hours,
                volunteer_rows: volunteer_rows,
                selected_sales_person_id: props.selected_sales_person_id,
                show_balance: props.show_balance,
                on_dbl_click: props.on_dbl_click,
            }
        },
        WorkingHoursLayout::Table => rsx! {
            TableLayout {
                rows: working_hours,
                volunteer_rows: volunteer_rows,
                selected_sales_person_id: props.selected_sales_person_id,
                on_dbl_click: props.on_dbl_click,
            }
        },
    }
}

#[derive(PartialEq, Clone, Props)]
struct LayoutInnerProps {
    rows: Vec<WorkingHoursMini>,
    /// Bereits nach Erfuellungsgrad sortiert (`sorted_volunteer_rows`).
    #[props(default)]
    volunteer_rows: Vec<VolunteerRow>,
    #[props(!optional)]
    selected_sales_person_id: Option<Uuid>,
    #[props(default = false)]
    show_balance: bool,
    on_dbl_click: EventHandler<Uuid>,
}

#[component]
fn CardsLayout(props: LayoutInnerProps) -> Element {
    let i18n = I18N.read().clone();
    rsx! {
        // VOL-LIST-01 (User-Entscheid 2026-12-01): bezahlte Mitarbeitende oben,
        // Freiwillige darunter — im Karten-Layout als zweite Gruppe unter der
        // ersten, analog zum Abschnitt in der Tabellenansicht. Die Umschaltung
        // zwischen Karten und Tabelle darf nicht entscheiden, OB die
        // Freiwilligen zu sehen sind.
        div { class: "flex flex-col gap-3",
            div {
                class: "grid gap-2 select-none",
                style: "grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));",
                for working_hour in props.rows.iter() {
                    {
                        let sales_person_id = working_hour.sales_person_id;
                        let actual = working_hour.actual_hours;
                        // ANZEIGESTELLE 1 von 3 (Phase 64, PSOLL-01). TARGET ist das
                        // Planungs-Soll: die feiertags- und abwesenheitsreduzierte ZUSAGE der
                        // Person [D-64-05] — genau die Zahl, die ein Planer beim Verteilen von
                        // Schichten ansieht, naemlich was die Person fuer die Woche zusagt.
                        // Die ehrenamtliche Zusage ist deshalb enthalten; ob die Stunden bezahlt
                        // sind, ist fuer die Planung unerheblich. Die Zahl ist auch fuer
                        // dynamische Vertraege und fuer 0-Stunden-Vertraege mit Zusage groesser 0
                        // und unterscheidet sich damit vom bilanzrelevanten Soll.
                        // Das Planungs-Soll bewegt die Bilanz NICHT; das Stundenkonto bleibt die
                        // maßgebliche Bilanzflaeche. Der Wert kommt fertig aus dem Backend, hier
                        // wird er nur gelesen (PSOLL-02).
                        // Das rohe dynamische Soll bleibt weiterhin untauglich als Anzeige-Ziel:
                        // der Band-Guard (HSP-03) haelt es frei vom automatisch angerechneten
                        // Feiertag, sodass ein derived Holiday darin nie erschiene. Das
                        // Planungs-Soll zieht Feiertage und Abwesenheiten backend-seitig ab.
                        // Folge fuer die Fortschrittsanzeige: Balken und Farbschwellen unten messen
                        // ab jetzt gegen diese Bindung. Fuer feste Vertraege ist das dieselbe Zahl
                        // wie bisher; fuer dynamische Vertraege waren sie bei einem Soll von Null
                        // degeneriert und werden hier erstmals aussagekraeftig.
                        let target = working_hour.planning_target_hours;
                        let actual_hours_str = format_hours(actual, 1);
                        let target_hours_str = format_hours(target, 1);
                        let balance_hours_str = format_hours(working_hour.balance_hours, 1);
                        let show_balance = props.show_balance;
                        let is_selected = Some(sales_person_id) == props.selected_sales_person_id;
                        let card_class = if is_selected {
                            "flex items-center gap-[10px] bg-accent-soft border border-accent rounded-md cursor-pointer"
                        } else {
                            "flex items-center gap-[10px] bg-surface border border-border rounded-md cursor-pointer hover:bg-surface-alt"
                        };
                        let bar_class = progress_bar_class(actual, target);
                        let hours_class = hours_text_class(actual, target);
                        let pct = progress_bar_percent(actual, target);
                        let bg_color = working_hour.background_color.clone();
                        rsx! {
                            div {
                                class: "{card_class}",
                                style: "padding: 10px 12px;",
                                ondoubleclick: move |_| props.on_dbl_click.call(sales_person_id),
                                span {
                                    class: "rounded-full flex-shrink-0",
                                    style: "width: 28px; height: 28px; background-color: {bg_color};",
                                    "aria-hidden": "true",
                                }
                                div { class: "flex-1 min-w-0",
                                    div { class: "text-small font-medium text-ink truncate",
                                        "{working_hour.sales_person_name}"
                                    }
                                    div {
                                        class: "font-mono tabular-nums text-micro {hours_class}",
                                        "{actual_hours_str} / {target_hours_str}h"
                                        if show_balance {
                                            span { class: "text-ink-muted ml-1", "({balance_hours_str})" }
                                        }
                                    }
                                    div {
                                        class: "bg-surface-2 rounded-[2px] mt-1 overflow-hidden",
                                        style: "height: 3px;",
                                        div {
                                            class: "h-full {bar_class}",
                                            style: "width: {pct}%;",
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if !props.volunteer_rows.is_empty() {
                div {
                    div { class: "text-micro font-bold text-ink-muted uppercase mb-1",
                        "{i18n.t(Key::VolunteerOverviewTitle)}"
                    }
                    div {
                        class: "grid gap-2 select-none",
                        style: "grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));",
                        for volunteer in props.volunteer_rows.iter() {
                            {
                                let sales_person_id = volunteer.sales_person_id;
                                let actual = volunteer.entered_hours;
                                // Zugesagte Stunden der Woche, ungekuerzt — fertig
                                // aus dem Backend, hier nur gelesen.
                                let target = volunteer.committed_hours;
                                let actual_hours_str = format_hours(actual, 1);
                                let target_hours_str = format_hours(target, 1);
                                let pct_str = volunteer_pct_text(volunteer.fulfillment_pct);
                                let is_selected = Some(sales_person_id) == props.selected_sales_person_id;
                                let card_class = if is_selected {
                                    "flex items-center gap-[10px] bg-accent-soft border border-accent rounded-md cursor-pointer"
                                } else {
                                    "flex items-center gap-[10px] bg-surface border border-border rounded-md cursor-pointer hover:bg-surface-alt"
                                };
                                let bar_class = progress_bar_class(actual, target);
                                let hours_class = hours_text_class(actual, target);
                                let pct = progress_bar_percent(actual, target);
                                let bg_color = volunteer.background_color.clone();
                                rsx! {
                                    div {
                                        class: "{card_class}",
                                        style: "padding: 10px 12px;",
                                        ondoubleclick: move |_| props.on_dbl_click.call(sales_person_id),
                                        span {
                                            class: "rounded-full flex-shrink-0",
                                            style: "width: 28px; height: 28px; background-color: {bg_color};",
                                            "aria-hidden": "true",
                                        }
                                        div { class: "flex-1 min-w-0",
                                            div { class: "text-small font-medium text-ink truncate",
                                                "{volunteer.sales_person_name}"
                                            }
                                            div {
                                                class: "font-mono tabular-nums text-micro {hours_class}",
                                                "{actual_hours_str} / {target_hours_str}h"
                                                span { class: "text-ink-muted ml-1", "({pct_str})" }
                                            }
                                            div {
                                                class: "bg-surface-2 rounded-[2px] mt-1 overflow-hidden",
                                                style: "height: 3px;",
                                                div {
                                                    class: "h-full {bar_class}",
                                                    style: "width: {pct}%;",
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn TableLayout(props: LayoutInnerProps) -> Element {
    let i18n = I18N.read().clone();
    let total_actual: f32 = props.rows.iter().map(|r| r.actual_hours).sum();
    // ANZEIGESTELLE 3 von 3 (Phase 64, PSOLL-01): die Fusszeile summiert die Spalte
    // darueber. Sie wechselt, weil die Zeilen-Stelle wechselt — bliebe sie stehen,
    // widerspraeche die Fusszeile ihrer eigenen Spalte. Zur Bedeutung des Werts siehe
    // den Kommentar an der Zeilen-Stelle in `TableLayout` weiter unten — es ist eine
    // Zusage-Groesse inklusive Ehrenamt [D-64-05], nicht das bilanzrelevante Soll.
    // Die Spaltensumme ueber Personen ist Darstellung, keine Ableitungsregel fuer den
    // Wert einer einzelnen Person — PSOLL-02 bleibt unberuehrt.
    let total_target: f32 = props.rows.iter().map(|r| r.planning_target_hours).sum();
    let total_actual_str = format_hours(total_actual, 1);
    let total_target_str = format_hours(total_target, 1);

    // VOL-LIST-01: eigene Summenzeile fuer den Freiwilligen-Abschnitt. Sie wird
    // NICHT mit der Summe der bezahlten Mitarbeitenden verrechnet — die beiden
    // Abschnitte beantworten verschiedene Fragen ("ist die Woche besetzt?" vs.
    // "tragen die Freiwilligen ihre Zusage?"), und eine gemeinsame Summe wuerde
    // beide unbrauchbar machen.
    let volunteer_total_actual: f32 = props.volunteer_rows.iter().map(|r| r.entered_hours).sum();
    let volunteer_total_target: f32 = props.volunteer_rows.iter().map(|r| r.committed_hours).sum();
    let volunteer_total_actual_str = format_hours(volunteer_total_actual, 1);
    let volunteer_total_target_str = format_hours(volunteer_total_target, 1);

    rsx! {
        div {
            class: "bg-surface border border-border rounded-lg overflow-hidden select-none w-fit max-w-full mx-auto",
            style: "overflow-x: auto;",
            table {
                class: "w-auto border-collapse text-body",
                thead {
                    tr {
                        class: "bg-surface-alt text-left",
                        th {
                            class: "px-[14px] py-2 text-micro font-bold text-ink-muted uppercase",
                            "{i18n.t(Key::WorkingHoursTableEmployee)}"
                        }
                        th {
                            class: "px-[14px] py-2 text-micro font-bold text-ink-muted uppercase text-right",
                            "{i18n.t(Key::WorkingHoursTableActual)}"
                        }
                        th {
                            class: "px-[14px] py-2 text-micro font-bold text-ink-muted uppercase text-right",
                            "{i18n.t(Key::WorkingHoursTableTarget)}"
                        }
                        th {
                            class: "px-[14px] py-2 text-micro font-bold text-ink-muted uppercase",
                            "{i18n.t(Key::WorkingHoursTableUtilization)}"
                        }
                        th {
                            class: "px-[14px] py-2 text-micro font-bold text-ink-muted uppercase text-right",
                            "{i18n.t(Key::Balance)}"
                        }
                    }
                }
                tbody {
                    for (idx, working_hour) in props.rows.iter().enumerate() {
                        {
                            let sales_person_id = working_hour.sales_person_id;
                            let actual = working_hour.actual_hours;
                            // ANZEIGESTELLE 2 von 3 (Phase 64, PSOLL-01). Dieselbe Information
                            // wie im Karten-Layout, nur dichter dargestellt: das Planungs-Soll
                            // als feiertags- und abwesenheitsreduzierte ZUSAGE der Person
                            // [D-64-05] — inklusive der ehrenamtlichen Zusage, auch fuer
                            // dynamische und fuer 0-Stunden-Vertraege groesser 0, ohne Wirkung
                            // auf die Bilanz, fertig berechnet aus dem Backend (PSOLL-02, nur
                            // gelesen).
                            // Diese Stelle wechselt gemeinsam mit dem Karten-Layout: wuerde nur
                            // dort gewechselt, zeigte dieselbe Person in der Tabelle 0 und in
                            // den Karten das Planungs-Soll — ein gemischter Zustand waere
                            // schlechter als der heutige einheitliche Fehler.
                            // Das rohe dynamische Soll bleibt untauglich als Anzeige-Ziel: der
                            // Band-Guard (HSP-03) haelt es frei vom automatisch angerechneten
                            // Feiertag.
                            let target = working_hour.planning_target_hours;
                            let balance = working_hour.balance_hours;
                            let actual_str = format_hours(actual, 1);
                            let target_str = format_hours(target, 1);
                            let balance_str = signed_hours_diff(balance, 0.0);
                            let balance_class = hours_text_class(balance, 0.0);
                            let bar_class = progress_bar_class(actual, target);
                            let pct = progress_bar_percent(actual, target);
                            let pct_int = pct.round() as i32;
                            let bg_color = working_hour.background_color.clone();
                            let is_selected = Some(sales_person_id) == props.selected_sales_person_id;
                            let row_class = if is_selected {
                                "border-t border-border bg-accent-soft cursor-pointer"
                            } else if idx % 2 == 0 {
                                "border-t border-border bg-surface-2 cursor-pointer hover:bg-surface-alt"
                            } else {
                                "border-t border-border bg-surface cursor-pointer hover:bg-surface-alt"
                            };
                            rsx! {
                                tr {
                                    class: "{row_class}",
                                    ondoubleclick: move |_| props.on_dbl_click.call(sales_person_id),
                                    td {
                                        class: "px-[14px] py-2",
                                        div {
                                            class: "flex items-center gap-[10px]",
                                            span {
                                                class: "rounded-full flex-shrink-0",
                                                style: "width: 22px; height: 22px; background-color: {bg_color};",
                                                "aria-hidden": "true",
                                            }
                                            span { class: "font-medium text-ink truncate",
                                                "{working_hour.sales_person_name}"
                                            }
                                        }
                                    }
                                    td {
                                        class: "font-mono tabular-nums px-[14px] py-2 text-right",
                                        "{actual_str}h"
                                    }
                                    td {
                                        class: "font-mono tabular-nums px-[14px] py-2 text-right text-ink-muted",
                                        "{target_str}h"
                                    }
                                    td {
                                        class: "px-[14px] py-2",
                                        style: "min-width: 140px;",
                                        div {
                                            class: "flex items-center gap-2",
                                            div {
                                                class: "flex-1 bg-surface-2 rounded-[3px] overflow-hidden",
                                                style: "height: 6px;",
                                                div {
                                                    class: "h-full {bar_class}",
                                                    style: "width: {pct}%;",
                                                }
                                            }
                                            span {
                                                class: "font-mono tabular-nums text-small font-normal text-ink-muted text-right",
                                                style: "min-width: 38px;",
                                                "{pct_int}%"
                                            }
                                        }
                                    }
                                    td {
                                        class: "font-mono tabular-nums px-[14px] py-2 text-right font-semibold {balance_class}",
                                        "{balance_str}"
                                    }
                                }
                            }
                        }
                    }
                    tr {
                        class: "border-t border-border-strong bg-surface-alt",
                        td {
                            class: "px-[14px] py-2 font-semibold text-ink-muted",
                            "{i18n.t(Key::WorkingHoursTableTotal)}"
                        }
                        td {
                            class: "font-mono tabular-nums px-[14px] py-2 text-right font-semibold",
                            "{total_actual_str}h"
                        }
                        td {
                            class: "font-mono tabular-nums px-[14px] py-2 text-right font-semibold text-ink-muted",
                            "{total_target_str}h"
                        }
                        td { class: "px-[14px] py-2" }
                        td { class: "px-[14px] py-2" }
                    }

                    // VOL-LIST-01 (User-Entscheid 2026-12-01): die Freiwilligen
                    // in DERSELBEN Tabelle, unter den bezahlten Mitarbeitenden
                    // und deren Summenzeile. Ist die Liste leer, entfaellt der
                    // ganze Abschnitt inklusive Zwischenueberschrift — siehe
                    // Prop-Doku `volunteer_rows`.
                    if !props.volunteer_rows.is_empty() {
                        tr { class: "border-t-2 border-border-strong bg-surface-alt",
                            td { class: "px-[14px] pt-3 pb-1", colspan: "5",
                                div { class: "text-micro font-bold text-ink-muted uppercase",
                                    "{i18n.t(Key::VolunteerOverviewTitle)}"
                                }
                            }
                        }
                        for (idx, volunteer) in props.volunteer_rows.iter().enumerate() {
                            {
                                let sales_person_id = volunteer.sales_person_id;
                                let actual = volunteer.entered_hours;
                                // Die Spalte "Soll" traegt fuer Freiwillige die
                                // ZUGESAGTEN Stunden der Woche, ungekuerzt
                                // (User-Korrektur 2026-12-01: schlicht anzeigen, wie
                                // viel jemand zugesagt hat — keine Reduktion durch
                                // Abwesenheiten). Fertig aus dem Backend, hier nur
                                // gelesen.
                                let target = volunteer.committed_hours;
                                let actual_str = format_hours(actual, 1);
                                let target_str = format_hours(target, 1);
                                let bar_class = progress_bar_class(actual, target);
                                // Der Balken ist Geometrie (gedeckelt auf 100), die ANGEZEIGTE
                                // Prozentzahl kommt dagegen fertig aus dem Backend
                                // (`fulfillment_pct`) — sie ist die maßgebliche Groesse und
                                // darf > 100 sein.
                                let pct = progress_bar_percent(actual, target);
                                let pct_str = volunteer_pct_text(volunteer.fulfillment_pct);
                                let bg_color = volunteer.background_color.clone();
                                let is_selected = Some(sales_person_id) == props.selected_sales_person_id;
                                let row_class = if is_selected {
                                    "border-t border-border bg-accent-soft cursor-pointer"
                                } else if idx % 2 == 0 {
                                    "border-t border-border bg-surface-2 cursor-pointer hover:bg-surface-alt"
                                } else {
                                    "border-t border-border bg-surface cursor-pointer hover:bg-surface-alt"
                                };
                                rsx! {
                                    tr {
                                        class: "{row_class}",
                                        ondoubleclick: move |_| props.on_dbl_click.call(sales_person_id),
                                        td {
                                            class: "px-[14px] py-2",
                                            div {
                                                class: "flex items-center gap-[10px]",
                                                span {
                                                    class: "rounded-full flex-shrink-0",
                                                    style: "width: 22px; height: 22px; background-color: {bg_color};",
                                                    "aria-hidden": "true",
                                                }
                                                span { class: "font-medium text-ink truncate",
                                                    "{volunteer.sales_person_name}"
                                                }
                                            }
                                        }
                                        td {
                                            class: "font-mono tabular-nums px-[14px] py-2 text-right",
                                            "{actual_str}h"
                                        }
                                        td {
                                            class: "font-mono tabular-nums px-[14px] py-2 text-right text-ink-muted",
                                            "{target_str}h"
                                        }
                                        td {
                                            class: "px-[14px] py-2",
                                            style: "min-width: 140px;",
                                            div {
                                                class: "flex items-center gap-2",
                                                div {
                                                    class: "flex-1 bg-surface-2 rounded-[3px] overflow-hidden",
                                                    style: "height: 6px;",
                                                    div {
                                                        class: "h-full {bar_class}",
                                                        style: "width: {pct}%;",
                                                    }
                                                }
                                                span {
                                                    class: "font-mono tabular-nums text-small font-normal text-ink-muted text-right",
                                                    style: "min-width: 38px;",
                                                    "{pct_str}"
                                                }
                                            }
                                        }
                                        // Die letzte Spalte ist das Stundenkonto
                                        // (`balance_hours`). Freiwilligen-Stunden laufen
                                        // nicht in die Bilanz, deshalb steht hier ein
                                        // Strich und nicht die Wochendifferenz: eine
                                        // Wochen-Differenz unter der Ueberschrift
                                        // "Stundenkonto" waere eine andere Groesse als in
                                        // den Zeilen darueber. Die Differenz ist aus Ist
                                        // und Soll und dem Prozentwert ohnehin ablesbar.
                                        td {
                                            class: "font-mono tabular-nums px-[14px] py-2 text-right text-ink-muted",
                                            "–"
                                        }
                                    }
                                }
                            }
                        }
                        tr {
                            class: "border-t border-border-strong bg-surface-alt",
                            td {
                                class: "px-[14px] py-2 font-semibold text-ink-muted",
                                "{i18n.t(Key::WorkingHoursTableTotal)}"
                            }
                            td {
                                class: "font-mono tabular-nums px-[14px] py-2 text-right font-semibold",
                                "{volunteer_total_actual_str}h"
                            }
                            td {
                                class: "font-mono tabular-nums px-[14px] py-2 text-right font-semibold text-ink-muted",
                                "{volunteer_total_target_str}h"
                            }
                            td { class: "px-[14px] py-2" }
                            td { class: "px-[14px] py-2" }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_bar_percent_caps_at_100() {
        assert_eq!(progress_bar_percent(12.0, 8.0), 100.0);
    }

    #[test]
    fn progress_bar_percent_zero_for_zero_target() {
        assert_eq!(progress_bar_percent(5.0, 0.0), 0.0);
    }

    #[test]
    fn progress_bar_percent_proportional() {
        assert!((progress_bar_percent(4.0, 8.0) - 50.0).abs() < 0.01);
    }

    #[test]
    fn progress_bar_percent_zero_for_zero_actual() {
        assert_eq!(progress_bar_percent(0.0, 8.0), 0.0);
    }

    #[test]
    fn progress_bar_class_under_target() {
        assert_eq!(progress_bar_class(5.0, 8.0), "bg-warn");
    }

    #[test]
    fn progress_bar_class_at_target() {
        assert_eq!(progress_bar_class(8.0, 8.0), "bg-good");
    }

    #[test]
    fn progress_bar_class_over_target() {
        assert_eq!(progress_bar_class(10.0, 8.0), "bg-good");
    }

    #[test]
    fn hours_text_class_under_target_is_warn() {
        assert_eq!(hours_text_class(5.0, 8.0), "text-warn");
    }

    #[test]
    fn hours_text_class_at_target_is_good() {
        assert_eq!(hours_text_class(8.0, 8.0), "text-good");
    }

    #[test]
    fn signed_hours_diff_positive_carries_plus() {
        assert_eq!(signed_hours_diff(22.0, 20.0), "+2.0h");
    }

    #[test]
    fn signed_hours_diff_negative_carries_minus() {
        assert_eq!(signed_hours_diff(15.0, 20.0), "-5.0h");
    }

    #[test]
    fn signed_hours_diff_exact_target_is_plus_zero() {
        assert_eq!(signed_hours_diff(20.0, 20.0), "+0.0h");
    }

    fn render(comp: fn() -> Element) -> String {
        let mut vdom = VirtualDom::new(comp);
        vdom.rebuild_in_place();
        dioxus_ssr::render(&vdom)
    }

    fn make_row(name: &str, color: &str, actual: f32, target: f32) -> WorkingHoursMini {
        WorkingHoursMini {
            sales_person_id: Uuid::nil(),
            sales_person_name: name.into(),
            expected_hours: target,
            planning_target_hours: target,
            dynamic_hours: target,
            actual_hours: actual,
            balance_hours: 0.0,
            background_color: color.into(),
        }
    }

    #[test]
    fn mini_overview_uses_auto_fit_grid() {
        fn app() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from([make_row("A", "#abc", 5.0, 8.0)].to_vec()),
                    selected_sales_person_id: None,
                    layout: WorkingHoursLayout::Cards,
                    on_dbl_click: |_| {},
                }
            }
        }
        let html = render(app);
        assert!(
            html.contains("repeat(auto-fit, minmax(180px, 1fr))"),
            "missing auto-fit grid: {html}"
        );
    }

    #[test]
    fn mini_overview_card_renders_color_dot() {
        fn app() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from([make_row("Alex", "#dbe0ff", 5.0, 8.0)].to_vec()),
                    selected_sales_person_id: None,
                    layout: WorkingHoursLayout::Cards,
                    on_dbl_click: |_| {},
                }
            }
        }
        let html = render(app);
        assert!(
            html.contains("background-color: #dbe0ff"),
            "missing color: {html}"
        );
        assert!(
            html.contains("rounded-full"),
            "missing rounded-full: {html}"
        );
        assert!(html.contains("28px"), "missing 28px size: {html}");
    }

    #[test]
    fn mini_overview_progress_bar_warn_color() {
        fn app() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from([make_row("A", "#abc", 5.0, 8.0)].to_vec()),
                    selected_sales_person_id: None,
                    layout: WorkingHoursLayout::Cards,
                    on_dbl_click: |_| {},
                }
            }
        }
        let html = render(app);
        assert!(html.contains("bg-warn"), "missing bg-warn: {html}");
    }

    #[test]
    fn mini_overview_progress_bar_good_color() {
        fn app() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from([make_row("A", "#abc", 8.0, 8.0)].to_vec()),
                    selected_sales_person_id: None,
                    layout: WorkingHoursLayout::Cards,
                    on_dbl_click: |_| {},
                }
            }
        }
        let html = render(app);
        assert!(html.contains("bg-good"), "missing bg-good: {html}");
    }

    #[test]
    fn mini_overview_selected_card_carries_accent() {
        const TEST_ID: Uuid = Uuid::from_u128(0x1234_5678_1234_5678_1234_5678_1234_5678);
        fn app() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from([WorkingHoursMini {
                        sales_person_id: TEST_ID,
                        sales_person_name: "Selected".into(),
                        expected_hours: 8.0,
                        planning_target_hours: 8.0,
                        dynamic_hours: 8.0,
                        actual_hours: 5.0,
                        balance_hours: 0.0,
                        background_color: "#abc".into(),
                    }].to_vec()),
                    selected_sales_person_id: Some(TEST_ID),
                    layout: WorkingHoursLayout::Cards,
                    on_dbl_click: |_| {},
                }
            }
        }
        let html = render(app);
        assert!(
            html.contains("bg-accent-soft"),
            "missing bg-accent-soft: {html}"
        );
        assert!(
            html.contains("border-accent"),
            "missing border-accent: {html}"
        );
    }

    #[test]
    fn mini_overview_show_balance_renders_parenthesized() {
        fn app() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from([WorkingHoursMini {
                        sales_person_id: Uuid::nil(),
                        sales_person_name: "A".into(),
                        expected_hours: 8.0,
                        planning_target_hours: 8.0,
                        dynamic_hours: 8.0,
                        actual_hours: 5.0,
                        balance_hours: -2.5,
                        background_color: "#abc".into(),
                    }].to_vec()),
                    selected_sales_person_id: None,
                    show_balance: true,
                    layout: WorkingHoursLayout::Cards,
                    on_dbl_click: |_| {},
                }
            }
        }
        let html = render(app);
        assert!(
            html.contains("(-2.5)") || html.contains("(-2,5)"),
            "missing parenthesized balance: {html}"
        );
    }

    #[test]
    fn mini_overview_no_legacy_color_classes() {
        fn app() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from([make_row("A", "#abc", 5.0, 8.0)].to_vec()),
                    selected_sales_person_id: None,
                    layout: WorkingHoursLayout::Cards,
                    on_dbl_click: |_| {},
                }
            }
        }
        let html = render(app);
        for forbidden in [
            "text-red-800",
            "text-green-800",
            "text-gray-600",
            "bg-gray-200",
        ] {
            assert!(
                !html.contains(forbidden),
                "unexpected legacy class `{}`: {}",
                forbidden,
                html
            );
        }
    }

    #[test]
    fn working_hours_mini_overview_no_legacy_classes_in_source() {
        let source = include_str!("working_hours_mini_overview.rs");
        // Strip the test module so the legacy-class assertions inside `assert!`
        // strings don't trigger the sweep.
        let production = source.split("#[cfg(test)]").next().unwrap_or(source);
        for forbidden in [
            "bg-gray-",
            "bg-white",
            "text-gray-",
            "text-blue-",
            "text-red-",
            "text-green-",
            "bg-blue-",
            "bg-green-",
            "bg-red-",
            "border-gray-",
            "border-black",
        ] {
            assert!(
                !production.contains(forbidden),
                "non-test source contains legacy class `{}`",
                forbidden
            );
        }
    }

    // ----- Table layout SSR tests -----

    #[test]
    fn table_layout_renders_table_with_thead_tbody_and_total_row() {
        fn app() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from([
                        make_row("Alice", "#abc", 5.0, 10.0),
                        make_row("Bob", "#def", 8.0, 8.0),
                        make_row("Charlie", "#ghi", 12.0, 10.0),
                    ].to_vec()),
                    selected_sales_person_id: None,
                    layout: WorkingHoursLayout::Table,
                    on_dbl_click: |_| {},
                }
            }
        }
        let html = render(app);
        assert!(html.contains("<table"), "missing <table>: {html}");
        assert!(html.contains("<thead"), "missing <thead>: {html}");
        assert!(html.contains("<tbody"), "missing <tbody>: {html}");
        // Three body rows + 1 total row + 1 header row = 5 <tr> total.
        let tr_count = html.matches("<tr").count();
        assert_eq!(
            tr_count, 5,
            "expected 5 <tr> elements, got {tr_count}: {html}"
        );
        // English default i18n: "Total"
        assert!(html.contains("Total"), "missing Total footer label: {html}");
    }

    #[test]
    fn table_layout_balance_positive_uses_text_good() {
        fn app() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from([WorkingHoursMini {
                        sales_person_id: Uuid::nil(),
                        sales_person_name: "A".into(),
                        expected_hours: 20.0,
                        planning_target_hours: 20.0,
                        dynamic_hours: 20.0,
                        actual_hours: 22.0,
                        balance_hours: 3.5,
                        background_color: "#abc".into(),
                    }].to_vec()),
                    selected_sales_person_id: None,
                    layout: WorkingHoursLayout::Table,
                    on_dbl_click: |_| {},
                }
            }
        }
        let html = render(app);
        assert!(html.contains("+3.5h"), "missing +3.5h balance: {html}");
        assert!(html.contains("text-good"), "missing text-good: {html}");
    }

    #[test]
    fn table_layout_balance_negative_uses_text_warn() {
        fn app() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from([WorkingHoursMini {
                        sales_person_id: Uuid::nil(),
                        sales_person_name: "A".into(),
                        expected_hours: 20.0,
                        planning_target_hours: 20.0,
                        dynamic_hours: 20.0,
                        actual_hours: 15.0,
                        balance_hours: -7.0,
                        background_color: "#abc".into(),
                    }].to_vec()),
                    selected_sales_person_id: None,
                    layout: WorkingHoursLayout::Table,
                    on_dbl_click: |_| {},
                }
            }
        }
        let html = render(app);
        assert!(html.contains("-7.0h"), "missing -7.0h balance: {html}");
        assert!(html.contains("text-warn"), "missing text-warn: {html}");
    }

    /// The balance column must reflect `balance_hours`, not `actual - target`.
    /// Why: a positive workload diff for the current week can coexist with a
    /// negative carry-over balance (or vice versa). Replacing the column was
    /// the whole point of this change.
    #[test]
    fn table_layout_balance_independent_of_actual_target_diff() {
        fn app() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    // Positive week diff (+2h) but a negative balance overall.
                    working_hours: Rc::from([WorkingHoursMini {
                        sales_person_id: Uuid::nil(),
                        sales_person_name: "A".into(),
                        expected_hours: 20.0,
                        planning_target_hours: 20.0,
                        dynamic_hours: 20.0,
                        actual_hours: 22.0,
                        balance_hours: -4.0,
                        background_color: "#abc".into(),
                    }].to_vec()),
                    selected_sales_person_id: None,
                    layout: WorkingHoursLayout::Table,
                    on_dbl_click: |_| {},
                }
            }
        }
        let html = render(app);
        assert!(
            html.contains("-4.0h"),
            "balance column must show balance_hours, not actual-target: {html}"
        );
        assert!(
            !html.contains("+2.0h"),
            "balance column must NOT show actual-target diff: {html}"
        );
    }

    #[test]
    fn table_layout_utilization_renders_progress_bar_and_percent() {
        fn app() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from([make_row("A", "#abc", 5.0, 10.0)].to_vec()),
                    selected_sales_person_id: None,
                    layout: WorkingHoursLayout::Table,
                    on_dbl_click: |_| {},
                }
            }
        }
        let html = render(app);
        assert!(html.contains("width: 50%"), "missing width: 50%: {html}");
        assert!(html.contains("50%"), "missing 50% label: {html}");
    }

    /// Footer aggregates actual and target hours, but deliberately does NOT
    /// aggregate balance — a sum of individual hour-account balances has no
    /// meaningful interpretation.
    #[test]
    fn table_layout_footer_aggregates_actual_and_target_but_not_balance() {
        fn app() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from([
                        WorkingHoursMini {
                            sales_person_id: Uuid::nil(),
                            sales_person_name: "A".into(),
                            expected_hours: 10.0,
                            planning_target_hours: 10.0,
                            dynamic_hours: 10.0,
                            actual_hours: 5.0,
                            balance_hours: -2.5,
                            background_color: "#abc".into(),
                        },
                        WorkingHoursMini {
                            sales_person_id: Uuid::nil(),
                            sales_person_name: "B".into(),
                            expected_hours: 10.0,
                            planning_target_hours: 10.0,
                            dynamic_hours: 10.0,
                            actual_hours: 12.0,
                            balance_hours: 4.5,
                            background_color: "#def".into(),
                        },
                    ].to_vec()),
                    selected_sales_person_id: None,
                    layout: WorkingHoursLayout::Table,
                    on_dbl_click: |_| {},
                }
            }
        }
        let html = render(app);
        // Per-row balances rendered in body cells.
        assert!(html.contains("-2.5h"), "missing row balance -2.5h: {html}");
        assert!(html.contains("+4.5h"), "missing row balance +4.5h: {html}");
        // Footer aggregates actual and target only.
        assert!(html.contains("17.0h"), "missing actual total 17.0h: {html}");
        assert!(html.contains("20.0h"), "missing target total 20.0h: {html}");
        // Sum of balance_hours would be -2.5 + 4.5 = +2.0; must not appear.
        assert!(
            !html.contains("+2.0h"),
            "balance must not be aggregated in footer: {html}"
        );
    }

    #[test]
    fn rows_render_alphabetical_in_both_layouts() {
        fn cards() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from([
                        make_row("Charlie", "#abc", 5.0, 10.0),
                        make_row("Alice", "#def", 5.0, 10.0),
                        make_row("Bob", "#ghi", 5.0, 10.0),
                    ].to_vec()),
                    selected_sales_person_id: None,
                    layout: WorkingHoursLayout::Cards,
                    on_dbl_click: |_| {},
                }
            }
        }
        fn table() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from([
                        make_row("Charlie", "#abc", 5.0, 10.0),
                        make_row("Alice", "#def", 5.0, 10.0),
                        make_row("Bob", "#ghi", 5.0, 10.0),
                    ].to_vec()),
                    selected_sales_person_id: None,
                    layout: WorkingHoursLayout::Table,
                    on_dbl_click: |_| {},
                }
            }
        }
        for html in [render(cards), render(table)] {
            let alice = html.find("Alice").expect("Alice missing");
            let bob = html.find("Bob").expect("Bob missing");
            let charlie = html.find("Charlie").expect("Charlie missing");
            assert!(alice < bob, "Alice should appear before Bob: {html}");
            assert!(bob < charlie, "Bob should appear before Charlie: {html}");
        }
    }

    #[test]
    fn table_layout_selected_row_carries_accent() {
        const TEST_ID: Uuid = Uuid::from_u128(0xaaaa_bbbb_cccc_dddd_eeee_ffff_0000_1111);
        fn app() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from([WorkingHoursMini {
                        sales_person_id: TEST_ID,
                        sales_person_name: "Selected".into(),
                        expected_hours: 8.0,
                        planning_target_hours: 8.0,
                        dynamic_hours: 8.0,
                        actual_hours: 5.0,
                        balance_hours: 0.0,
                        background_color: "#abc".into(),
                    }].to_vec()),
                    selected_sales_person_id: Some(TEST_ID),
                    layout: WorkingHoursLayout::Table,
                    on_dbl_click: |_| {},
                }
            }
        }
        let html = render(app);
        assert!(
            html.contains("bg-accent-soft"),
            "missing bg-accent-soft on selected row: {html}"
        );
    }

    /// The balance column belongs at the right edge — utilization (the
    /// progress bar) is the at-a-glance signal, balance is the deep-detail
    /// follow-up. Verified at the rendered-HTML level so we catch a
    /// reordering regression even if the source structure changes.
    #[test]
    fn table_layout_balance_column_is_right_of_utilization() {
        fn app() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from([WorkingHoursMini {
                        sales_person_id: Uuid::nil(),
                        sales_person_name: "A".into(),
                        expected_hours: 10.0,
                        planning_target_hours: 10.0,
                        dynamic_hours: 10.0,
                        actual_hours: 5.0,
                        balance_hours: 1.5,
                        background_color: "#abc".into(),
                    }].to_vec()),
                    selected_sales_person_id: None,
                    layout: WorkingHoursLayout::Table,
                    on_dbl_click: |_| {},
                }
            }
        }
        let html = render(app);
        let utilization = html.find("Utilization").expect("Utilization header missing");
        let balance = html.find("Balance").expect("Balance header missing");
        assert!(
            utilization < balance,
            "Balance header must appear after Utilization in the rendered table: {html}"
        );
    }

    /// The trailing column is the locked anchor for the "Stundenkonto"
    /// (balance) label. Reading at the source level keeps the assertion robust
    /// against locale switches in test setup.
    #[test]
    fn table_layout_uses_balance_key_for_trailing_column_header() {
        let source = include_str!("working_hours_mini_overview.rs");
        let production = source.split("#[cfg(test)]").next().unwrap_or(source);
        let table_block = production
            .split_once("fn TableLayout")
            .map(|(_, after)| after)
            .expect("TableLayout function not found in source");
        assert!(
            table_block.contains("Key::Balance"),
            "TableLayout source must reference Key::Balance for the column header"
        );
        assert!(
            !table_block.contains("Key::WorkingHoursTableDifference"),
            "TableLayout source must no longer reference the legacy difference key"
        );
    }

    #[test]
    fn table_layout_wires_ondoubleclick_in_source() {
        // Dioxus SSR does not emit event-handler attributes into the rendered
        // HTML, so we verify the wiring at the source level: the production
        // `TableLayout` body must contain `ondoubleclick:` on its row element.
        let source = include_str!("working_hours_mini_overview.rs");
        let production = source.split("#[cfg(test)]").next().unwrap_or(source);
        let table_block = production
            .split_once("fn TableLayout")
            .map(|(_, after)| after)
            .expect("TableLayout function not found in source");
        assert!(
            table_block.contains("ondoubleclick:"),
            "TableLayout source must wire ondoubleclick on a row"
        );
        assert!(
            table_block.contains("on_dbl_click.call"),
            "TableLayout source must call on_dbl_click handler"
        );
    }

    // ----- UI-01: max-width + Zebra-Striping tests -----

    #[test]
    fn table_layout_container_has_max_width() {
        fn app() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from([make_row("Alice", "#abc", 5.0, 10.0)].to_vec()),
                    selected_sales_person_id: None,
                    layout: WorkingHoursLayout::Table,
                    on_dbl_click: |_| {},
                }
            }
        }
        let html = render(app);
        // UI-01 (überarbeitet): Container schrumpft auf Inhaltsbreite (w-fit) und
        // ist zentriert (mx-auto), gedeckelt auf max-w-full — statt fix auf 1024px
        // (max-w-5xl) zu strecken, was die rechte Tabellenhälfte leer ließ.
        assert!(
            html.contains("w-fit") && html.contains("mx-auto"),
            "TableLayout container must shrink to content (w-fit) and center (mx-auto): {html}"
        );
    }

    #[test]
    fn table_layout_zebra_even_row_has_surface2() {
        fn app() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from([
                        make_row("Alice", "#abc", 5.0, 10.0),
                        make_row("Bob", "#def", 8.0, 8.0),
                    ].to_vec()),
                    selected_sales_person_id: None,
                    layout: WorkingHoursLayout::Table,
                    on_dbl_click: |_| {},
                }
            }
        }
        let html = render(app);
        // Check that at least one <tr> opening tag contains bg-surface-2 (zebra stripe on row).
        // We iterate over all <tr...> opening tags and check if any has bg-surface-2.
        let tr_open_tags: Vec<&str> = html
            .split("<tr")
            .skip(1) // skip before first <tr
            .filter_map(|s| s.split('>').next())
            .collect();
        let has_zebra_row = tr_open_tags.iter().any(|tag| tag.contains("bg-surface-2"));
        assert!(
            has_zebra_row,
            "TableLayout must have at least one <tr> with bg-surface-2 as zebra stripe: {html}"
        );
    }

    #[test]
    fn table_layout_selected_row_wins_over_zebra() {
        const TEST_ID: Uuid = Uuid::from_u128(0x9999_8888_7777_6666_5555_4444_3333_2222);
        fn app() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from([
                        WorkingHoursMini {
                            sales_person_id: TEST_ID,
                            sales_person_name: "Selected".into(),
                            expected_hours: 8.0,
                            planning_target_hours: 8.0,
                            dynamic_hours: 8.0,
                            actual_hours: 5.0,
                            balance_hours: 0.0,
                            background_color: "#abc".into(),
                        },
                        make_row("Other", "#def", 8.0, 8.0),
                    ].to_vec()),
                    selected_sales_person_id: Some(TEST_ID),
                    layout: WorkingHoursLayout::Table,
                    on_dbl_click: |_| {},
                }
            }
        }
        let html = render(app);
        assert!(
            html.contains("bg-accent-soft"),
            "selected row must carry bg-accent-soft: {html}"
        );
        // The selected row (index 0 = even) must NOT get bg-surface-2 when selected
        // Verify by checking that bg-accent-soft appears before bg-surface-2
        // (selected is always first row here, even row index → would be bg-surface-2 without fix)
        let accent_pos = html.find("bg-accent-soft").expect("bg-accent-soft must be present");
        // Confirm the <tr> opening tag containing bg-accent-soft does NOT also carry bg-surface-2.
        // We extract just the <tr ...> opening tag (up to the first '>') to avoid matching
        // bg-surface-2 that legitimately appears inside child elements (e.g. progress bar).
        let tr_start = html[..accent_pos].rfind("<tr").expect("<tr before accent-soft");
        let tr_tag_end = html[tr_start..].find('>').map(|p| tr_start + p + 1).expect("'>' closing <tr>");
        let tr_open_tag = &html[tr_start..tr_tag_end];
        assert!(
            !tr_open_tag.contains("bg-surface-2"),
            "selected row's <tr> class must NOT carry bg-surface-2 (selected wins over zebra): {tr_open_tag}"
        );
    }

    // ----- Phase 64: Planungs-Soll (PSOLL-01, PSOLL-02) -----

    /// Zwei Zeilen eines dynamischen Vertrags: bilanzrelevantes Soll 0, aber ein
    /// Planungs-Soll von 20 bzw. 10. Genau diese Konstellation meldet der
    /// Origin-Todo — heute steht in der Uebersicht deshalb eine Null.
    fn dynamic_contract_rows() -> Vec<WorkingHoursMini> {
        vec![
            WorkingHoursMini {
                sales_person_id: Uuid::nil(),
                sales_person_name: "Dyn A".into(),
                expected_hours: 0.0,
                planning_target_hours: 20.0,
                dynamic_hours: 40.0,
                actual_hours: 12.0,
                balance_hours: 0.0,
                background_color: "#abc".into(),
            },
            WorkingHoursMini {
                sales_person_id: Uuid::nil(),
                sales_person_name: "Dyn B".into(),
                expected_hours: 0.0,
                planning_target_hours: 10.0,
                dynamic_hours: 40.0,
                actual_hours: 3.0,
                balance_hours: 0.0,
                background_color: "#def".into(),
            },
        ]
    }

    /// PSOLL-01: Beide Layouts UND die Summenzeile zeigen das Planungs-Soll.
    /// Vor der Umstellung ist dieser Test rot, weil das bilanzrelevante Soll
    /// eines dynamischen Vertrags 0 ist und die Uebersicht diese Null rendert.
    #[test]
    fn working_hours_mini_overview_dynamic_contract_shows_planning_target() {
        fn cards_app() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from(dynamic_contract_rows()),
                    selected_sales_person_id: None,
                    layout: WorkingHoursLayout::Cards,
                    on_dbl_click: |_| {},
                }
            }
        }
        fn table_app() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from(dynamic_contract_rows()),
                    selected_sales_person_id: None,
                    layout: WorkingHoursLayout::Table,
                    on_dbl_click: |_| {},
                }
            }
        }

        let cards_html = render(cards_app);
        assert!(
            cards_html.contains("12.0 / 20.0h"),
            "card layout must show the planning target (20.0), not the balance-relevant Soll: {cards_html}"
        );
        assert!(
            !cards_html.contains("12.0 / 0.0h"),
            "card layout must not show the zero balance-relevant Soll of a dynamic contract: {cards_html}"
        );

        let table_html = render(table_app);
        assert!(
            table_html.contains(">20.0h<"),
            "table row must show the planning target 20.0h: {table_html}"
        );
        assert!(
            table_html.contains(">10.0h<"),
            "table row must show the planning target 10.0h: {table_html}"
        );
        assert!(
            table_html.contains(">30.0h<"),
            "table footer must sum the planning targets to 30.0h: {table_html}"
        );
        assert!(
            !table_html.contains(">0.0h<"),
            "no target cell may render the zero balance-relevant Soll: {table_html}"
        );
    }

    /// PSOLL-02: Das Frontend LIEST das Planungs-Soll nur — keine Ableitung, kein
    /// Fallback, keine Rechnung. Nach dem Muster des Klassen-Sweeps oben wird die
    /// Produktionsregion ueber den Split an der Test-Attribut-Zeichenkette
    /// isoliert; deshalb treffen die Suchbegriffe dieses Testmoduls sich nicht
    /// selbst.
    ///
    /// Drei Assertion-Bloecke, jeder gegen eine andere Rueckfall-Form:
    /// die Zahl der Feldzugriffe schlaegt bei einem zusaetzlichen Zweig aus, das
    /// Verbot der alten Felder schlaegt bei einem `else`-Fallback aus, und die
    /// Operator-Pruefung schlaegt bei einer Umrechnung aus.
    #[test]
    fn working_hours_mini_overview_reads_planning_target_only() {
        let source = include_str!("working_hours_mini_overview.rs");
        let production = source.split("#[cfg(test)]").next().unwrap_or(source);

        let field = ".planning_target_hours";
        let hits: Vec<usize> = production.match_indices(field).map(|(i, _)| i).collect();
        assert_eq!(
            hits.len(),
            3,
            "production region must read the planning target at exactly the three display sites \
             (cards target, table row target, table footer total), found {}",
            hits.len()
        );

        for legacy in [".expected_hours", ".dynamic_hours"] {
            assert!(
                !production.contains(legacy),
                "production region must no longer read `{legacy}` — the display sites switched to the planning target"
            );
        }

        for idx in hits {
            let tail = production[idx + field.len()..].trim_start_matches([' ', '\t']);
            let next = tail.chars().next().unwrap_or(';');
            assert!(
                !matches!(next, '+' | '-' | '*' | '/'),
                "arithmetic operator `{next}` directly after the planning-target field — the frontend must read it, not compute with it"
            );
        }
    }

    // ----- VOL-LIST-01: Freiwillige im selben Tabellenkoerper -----

    fn make_volunteer(name: &str, committed: f32, entered: f32, pct: Option<f32>) -> VolunteerRow {
        VolunteerRow {
            sales_person_id: Uuid::new_v4(),
            sales_person_name: name.into(),
            background_color: "#cccccc".into(),
            committed_hours: committed,
            entered_hours: entered,
            fulfillment_pct: pct,
        }
    }

    /// VOL-LIST-03: Zeilen ohne Zusage verschwinden aus der Tabelle. Das ist
    /// der Filter, der die Uebersicht in der Planung lesbar haelt.
    #[test]
    fn visible_volunteer_rows_drops_rows_without_pledge() {
        let rows = vec![
            make_volunteer("Mit Zusage", 6.0, 3.0, Some(50.0)),
            make_volunteer("Ohne Zusage", 0.0, 0.0, None),
        ];
        let names: Vec<String> = visible_volunteer_rows(&rows)
            .iter()
            .map(|r| r.sales_person_name.to_string())
            .collect();
        assert_eq!(names, vec!["Mit Zusage".to_string()]);
    }

    /// Der Filter entscheidet an der Zusage, NICHT an den eingetragenen
    /// Stunden: wer zugesagt und nichts geleistet hat, ist genau der Fall, den
    /// die planende Person sehen will.
    #[test]
    fn visible_volunteer_rows_keeps_pledge_without_entered_hours() {
        let rows = vec![make_volunteer("Sieglinde", 4.0, 0.0, Some(0.0))];
        assert_eq!(visible_volunteer_rows(&rows).len(), 1);
    }

    /// Umgekehrt: eingetragene Stunden ohne Zusage retten die Zeile NICHT.
    /// Bewusste Konsequenz des User-Wunsches "nur mit Soll > 0" — hier
    /// festgehalten, damit die Entscheidung sichtbar ist und nicht als
    /// Versehen gelesen wird.
    #[test]
    fn visible_volunteer_rows_drops_entered_hours_without_pledge() {
        let rows = vec![make_volunteer("Spontan", 0.0, 5.0, None)];
        assert!(visible_volunteer_rows(&rows).is_empty());
    }

    /// Sortierung bleibt die von `sorted_volunteer_rows` — der Filter stellt
    /// sie nicht um.
    #[test]
    fn visible_volunteer_rows_keeps_fulfillment_order() {
        let rows = vec![
            make_volunteer("Vera", 6.0, 6.0, Some(100.0)),
            make_volunteer("Ohne", 0.0, 0.0, None),
            make_volunteer("Kai", 6.0, 1.0, Some(16.7)),
        ];
        let names: Vec<String> = visible_volunteer_rows(&rows)
            .iter()
            .map(|r| r.sales_person_name.to_string())
            .collect();
        assert_eq!(names, vec!["Kai".to_string(), "Vera".to_string()]);
    }

    /// Kernzweck des Abschnitts: der schwaechste Erfuellungsgrad steht oben.
    /// Die bezahlten Zeilen sind nach Namen sortiert, die Freiwilligen
    /// ausdruecklich NICHT.
    #[test]
    fn sorted_volunteer_rows_puts_lowest_fulfillment_first() {
        let rows = vec![
            make_volunteer("Vera", 6.0, 6.0, Some(100.0)),
            make_volunteer("Kai", 6.0, 1.0, Some(16.7)),
            make_volunteer("Sieglinde", 4.0, 0.0, Some(0.0)),
        ];
        let names: Vec<String> = sorted_volunteer_rows(&rows)
            .iter()
            .map(|r| r.sales_person_name.to_string())
            .collect();
        assert_eq!(
            names,
            vec![
                "Sieglinde".to_string(),
                "Kai".to_string(),
                "Vera".to_string()
            ]
        );
    }

    /// Zeilen ohne Zusage koennen ihre Zusage nicht verfehlen und duerfen
    /// daher nicht als schlechtester Fall oben stehen.
    #[test]
    fn sorted_volunteer_rows_puts_rows_without_pledge_last() {
        let rows = vec![
            make_volunteer("Ohne Zusage", 0.0, 3.0, None),
            make_volunteer("Sieglinde", 4.0, 0.0, Some(0.0)),
            make_volunteer("Vera", 6.0, 6.0, Some(100.0)),
        ];
        let names: Vec<String> = sorted_volunteer_rows(&rows)
            .iter()
            .map(|r| r.sales_person_name.to_string())
            .collect();
        assert_eq!(
            names,
            vec![
                "Sieglinde".to_string(),
                "Vera".to_string(),
                "Ohne Zusage".to_string()
            ]
        );
    }

    /// Gleicher Erfuellungsgrad -> Name entscheidet, damit die Reihenfolge
    /// zwischen zwei Renderings nicht springt.
    #[test]
    fn sorted_volunteer_rows_is_deterministic_on_ties() {
        let rows = vec![
            make_volunteer("Zoe", 4.0, 2.0, Some(50.0)),
            make_volunteer("Anna", 4.0, 2.0, Some(50.0)),
        ];
        let names: Vec<String> = sorted_volunteer_rows(&rows)
            .iter()
            .map(|r| r.sales_person_name.to_string())
            .collect();
        assert_eq!(names, vec!["Anna".to_string(), "Zoe".to_string()]);
    }

    /// Ohne Zusage ein Strich — "0 %" waere eine Aussage, die die Daten nicht
    /// tragen.
    #[test]
    fn volunteer_pct_text_uses_dash_without_pledge() {
        assert_eq!(volunteer_pct_text(None), "–");
        assert_eq!(volunteer_pct_text(Some(0.0)), "0%");
        assert_eq!(volunteer_pct_text(Some(16.7)), "17%");
        assert_eq!(volunteer_pct_text(Some(100.0)), "100%");
    }

    /// User-Entscheid 2026-12-01: EINE Tabelle — bezahlte Mitarbeitende oben,
    /// Freiwillige darunter. Am gerenderten HTML geprueft, damit ein Umbau der
    /// Quellstruktur die Reihenfolge nicht unbemerkt umdreht.
    #[test]
    fn table_layout_renders_volunteers_below_paid_employees() {
        fn app() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from([make_row("Paula Paid", "#abc", 5.0, 10.0)].to_vec()),
                    volunteer_rows: Rc::from(
                        [make_volunteer("Vera Volunteer", 6.0, 6.0, Some(100.0))].to_vec(),
                    ),
                    selected_sales_person_id: None,
                    layout: WorkingHoursLayout::Table,
                    on_dbl_click: |_| {},
                }
            }
        }
        let html = render(app);
        // Genau EIN <table>-Element: die Freiwilligen stehen im selben
        // Tabellenkoerper, nicht in einer zweiten Tabelle darunter.
        assert_eq!(
            html.matches("<table").count(),
            1,
            "volunteers must share the single hours table: {html}"
        );
        let paid = html.find("Paula Paid").expect("paid row missing");
        let heading = html.find("Volunteers").expect("volunteer heading missing");
        let volunteer = html.find("Vera Volunteer").expect("volunteer row missing");
        assert!(
            paid < heading && heading < volunteer,
            "order must be paid rows, heading, volunteer rows: {html}"
        );
    }

    /// Leere Liste = kein Planner (Backend-403 -> leere Liste) ODER keine
    /// aktiven Freiwilligen. Dann darf nicht einmal die
    /// Zwischenueberschrift erscheinen, sonst waere die Existenz des
    /// Abschnitts verraten.
    #[test]
    fn table_layout_hides_volunteer_section_when_empty() {
        fn app() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from([make_row("Paula Paid", "#abc", 5.0, 10.0)].to_vec()),
                    selected_sales_person_id: None,
                    layout: WorkingHoursLayout::Table,
                    on_dbl_click: |_| {},
                }
            }
        }
        let html = render(app);
        assert!(
            !html.contains("Volunteers"),
            "volunteer heading must not render for an empty list: {html}"
        );
    }

    /// Die Umschaltung Karten/Tabelle darf nicht entscheiden, OB die
    /// Freiwilligen zu sehen sind.
    #[test]
    fn cards_layout_renders_volunteer_group_below_paid_cards() {
        fn app() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from([make_row("Paula Paid", "#abc", 5.0, 10.0)].to_vec()),
                    volunteer_rows: Rc::from(
                        [make_volunteer("Vera Volunteer", 6.0, 6.0, Some(100.0))].to_vec(),
                    ),
                    selected_sales_person_id: None,
                    layout: WorkingHoursLayout::Cards,
                    on_dbl_click: |_| {},
                }
            }
        }
        let html = render(app);
        let paid = html.find("Paula Paid").expect("paid card missing");
        let volunteer = html.find("Vera Volunteer").expect("volunteer card missing");
        assert!(paid < volunteer, "volunteer cards must come last: {html}");
        assert!(
            html.contains("Volunteers"),
            "volunteer group heading missing: {html}"
        );
    }

    #[test]
    fn cards_layout_hides_volunteer_group_when_empty() {
        fn app() -> Element {
            rsx! {
                WorkingHoursMiniOverview {
                    working_hours: Rc::from([make_row("Paula Paid", "#abc", 5.0, 10.0)].to_vec()),
                    selected_sales_person_id: None,
                    layout: WorkingHoursLayout::Cards,
                    on_dbl_click: |_| {},
                }
            }
        }
        let html = render(app);
        assert!(
            !html.contains("Volunteers"),
            "volunteer group must not render for an empty list: {html}"
        );
    }
}
