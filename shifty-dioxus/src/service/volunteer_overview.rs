//! VOL-LIST-01 — Coroutine-Service fuer die Freiwilligen-Uebersicht.
//!
//! Gebaut wie `working_hours_mini`: ein Global-Signal, eine Action, und der
//! Week-Guard gegen veraltete Antworten bei schnellem Wochenwechsel
//! (SC3 / D-30-02).

use std::rc::Rc;

use dioxus::prelude::*;
use futures_util::StreamExt;

use crate::{loader, state::volunteer_overview::VolunteerRow};

use super::{
    config::CONFIG,
    error::{ErrorStore, ERROR_STORE},
    week_guard::{is_current_selection, SELECTED_WEEK},
};

pub static VOLUNTEER_OVERVIEW: GlobalSignal<Rc<[VolunteerRow]>> = Signal::global(|| [].into());

pub enum VolunteerOverviewAction {
    /// (year, week)
    LoadWeek(u32, u8),
}

pub async fn volunteer_overview_service(mut rx: UnboundedReceiver<VolunteerOverviewAction>) {
    while let Some(action) = rx.next().await {
        match action {
            VolunteerOverviewAction::LoadWeek(year, week) => {
                let rows =
                    loader::load_volunteer_overview_for_week(CONFIG.read().clone(), year, week)
                        .await;
                match rows {
                    Ok(rows) => {
                        // Veraltete Antwort still verwerfen, wenn inzwischen eine
                        // andere Woche gewaehlt wurde (SC3).
                        if is_current_selection((year, week), *SELECTED_WEEK.read()) {
                            *VOLUNTEER_OVERVIEW.write() = rows;
                        }
                    }
                    Err(err) => {
                        *ERROR_STORE.write() = ErrorStore { error: Some(err) };
                    }
                }
            }
        }
    }
}
