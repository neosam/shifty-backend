//! VOL-LIST-01 — Zeile des Freiwilligen-Abschnitts in der Stundentabelle des
//! Schichtplans (User-Entscheid 2026-12-01: EINE Tabelle, bezahlte
//! Mitarbeitende oben, Freiwillige darunter — `WorkingHoursMiniOverview`,
//! Prop `volunteer_rows`).
//!
//! Reiner Transport-Spiegel. Alle Zahlen kommen fertig gerechnet aus dem
//! Backend (`GET /report/volunteers/week/{year}/{week}`) — hier wird
//! **nichts** abgeleitet, kein Fallback, keine Rechnung (Fat Backend, Thin
//! Client; dieselbe Regel wie bei `WorkingHoursMini::planning_target_hours`).

use crate::base_types::ImStr;
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq)]
pub struct VolunteerRow {
    pub sales_person_id: Uuid,
    pub sales_person_name: ImStr,
    pub background_color: ImStr,
    /// Zugesagte Stunden der Woche — **ungekuerzt**. Keine Reduktion durch
    /// Abwesenheiten oder Feiertage (User-Korrektur 2026-12-01).
    pub committed_hours: f32,
    /// Eingetragene (automatisch berechnete) Freiwilligen-Stunden: Buchungen
    /// im Schichtplan PLUS manuelle VolunteerWork-Eintraege PLUS Stunden ohne
    /// Vertragszeile.
    pub entered_hours: f32,
    /// Erfuellungsgrad in Prozent, `entered_hours / committed_hours`. `None`,
    /// wenn keine Zusage vorliegt — dann ist ein Prozentwert bedeutungslos
    /// und die UI zeigt einen Strich statt "0 %".
    pub fulfillment_pct: Option<f32>,
}
