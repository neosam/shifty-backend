use std::sync::Arc;

// Phase 55 (55-03): Rebooking-Reconciliation-TOs (F3 + F5-Modell-B) in eigenem
// Modul (D-55-Pin) statt Aufblaehung dieser lib.rs.
pub mod rebooking;

use serde::{Deserialize, Serialize};
#[cfg(feature = "service-impl")]
use service::booking_information::{
    BookingInformation, SalesPersonAbsence, WeeklySummary, WorkingHoursPerSalesPerson,
};
#[cfg(feature = "service-impl")]
use service::{booking::Booking, sales_person::SalesPerson};
#[cfg(feature = "service-impl")]
use service::person_detail::{CreatePersonEntry, PersonFacet};
#[cfg(feature = "service-impl")]
use service::person_directory::{PersonEntry, PersonKind};
#[cfg(feature = "service-impl")]
use shifty_utils::{derive_from_reference, LazyLoad};
use time::{PrimitiveDateTime, Weekday};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, ToSchema)]
pub struct ShiftplanTO {
    #[serde(default)]
    pub id: Uuid,
    pub name: Arc<str>,
    #[serde(default)]
    pub is_planning: bool,
    #[serde(default)]
    pub deleted: Option<PrimitiveDateTime>,
    #[serde(rename = "$version")]
    #[serde(default)]
    pub version: Uuid,
}
#[cfg(feature = "service-impl")]
impl From<&service::shiftplan_catalog::Shiftplan> for ShiftplanTO {
    fn from(shiftplan: &service::shiftplan_catalog::Shiftplan) -> Self {
        Self {
            id: shiftplan.id,
            name: shiftplan.name.clone(),
            is_planning: shiftplan.is_planning,
            deleted: shiftplan.deleted,
            version: shiftplan.version,
        }
    }
}
#[cfg(feature = "service-impl")]
impl From<&ShiftplanTO> for service::shiftplan_catalog::Shiftplan {
    fn from(to: &ShiftplanTO) -> Self {
        Self {
            id: to.id,
            name: to.name.clone(),
            is_planning: to.is_planning,
            deleted: to.deleted,
            version: to.version,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct UserTO {
    pub name: String,
}
#[cfg(feature = "service-impl")]
impl From<&service::User> for UserTO {
    fn from(user: &service::User) -> Self {
        Self {
            name: user.name.to_string(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct RoleTO {
    pub name: String,
}
#[cfg(feature = "service-impl")]
impl From<&service::Role> for RoleTO {
    fn from(role: &service::Role) -> Self {
        Self {
            name: role.name.to_string(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct PrivilegeTO {
    pub name: String,
}
#[cfg(feature = "service-impl")]
impl From<&service::Privilege> for PrivilegeTO {
    fn from(privilege: &service::Privilege) -> Self {
        Self {
            name: privilege.name.to_string(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UserRole {
    pub user: String,
    pub role: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct RolePrivilege {
    pub role: String,
    pub privilege: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, ToSchema)]
pub struct BookingTO {
    #[serde(default)]
    pub id: Uuid,
    pub sales_person_id: Uuid,
    pub slot_id: Uuid,
    pub calendar_week: i32,
    pub year: u32,
    #[serde(default)]
    pub created: Option<PrimitiveDateTime>,
    #[serde(default)]
    pub deleted: Option<PrimitiveDateTime>,
    #[serde(default)]
    pub created_by: Option<Arc<str>>,
    #[serde(default)]
    pub deleted_by: Option<Arc<str>>,
    #[serde(rename = "$version")]
    #[serde(default)]
    pub version: Uuid,
}
#[cfg(feature = "service-impl")]
impl From<&Booking> for BookingTO {
    fn from(booking: &Booking) -> Self {
        Self {
            id: booking.id,
            sales_person_id: booking.sales_person_id,
            slot_id: booking.slot_id,
            calendar_week: booking.calendar_week,
            year: booking.year,
            created: booking.created,
            deleted: booking.deleted,
            created_by: booking.created_by.clone(),
            deleted_by: booking.deleted_by.clone(),
            version: booking.version,
        }
    }
}
#[cfg(feature = "service-impl")]
impl From<&BookingTO> for Booking {
    fn from(booking: &BookingTO) -> Self {
        Self {
            id: booking.id,
            sales_person_id: booking.sales_person_id,
            slot_id: booking.slot_id,
            calendar_week: booking.calendar_week,
            year: booking.year,
            created: booking.created,
            deleted: booking.deleted,
            created_by: booking.created_by.clone(),
            deleted_by: booking.deleted_by.clone(),
            version: booking.version,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, ToSchema)]
pub struct BookingLogTO {
    pub year: u32,
    pub calendar_week: u8,
    pub day_of_week: DayOfWeekTO,
    pub name: Arc<str>,
    #[schema(value_type = String, format = "time")]
    pub time_from: time::Time,
    #[schema(value_type = String, format = "time")]
    pub time_to: time::Time,
    #[schema(value_type = String, format = "date-time")]
    pub created: PrimitiveDateTime,
    #[serde(default)]
    #[schema(value_type = Option<String>, format = "date-time")]
    pub deleted: Option<PrimitiveDateTime>,
    #[serde(default)]
    pub created_by: Option<Arc<str>>,
    #[serde(default)]
    pub deleted_by: Option<Arc<str>>,
}

#[cfg(feature = "service-impl")]
impl From<&service::booking_log::BookingLog> for BookingLogTO {
    fn from(log: &service::booking_log::BookingLog) -> Self {
        Self {
            year: log.year,
            calendar_week: log.calendar_week,
            day_of_week: log.day_of_week.into(),
            name: log.name.clone(),
            time_from: log.time_from,
            time_to: log.time_to,
            created: log.created,
            deleted: log.deleted,
            created_by: log.created_by.clone(),
            deleted_by: log.deleted_by.clone(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, ToSchema)]
pub struct SalesPersonTO {
    #[serde(default)]
    pub id: Uuid,
    pub name: Arc<str>,
    pub background_color: Arc<str>,
    #[serde(default)]
    pub is_paid: Option<bool>,
    #[serde(default)]
    pub inactive: bool,
    #[serde(default)]
    pub deleted: Option<time::PrimitiveDateTime>,
    #[serde(rename = "$version")]
    #[serde(default)]
    pub version: Uuid,
}
#[cfg(feature = "service-impl")]
impl From<&SalesPerson> for SalesPersonTO {
    fn from(sales_person: &SalesPerson) -> Self {
        Self {
            id: sales_person.id,
            name: sales_person.name.clone(),
            background_color: sales_person.background_color.clone(),
            is_paid: sales_person.is_paid,
            inactive: sales_person.inactive,
            deleted: sales_person.deleted,
            version: sales_person.version,
        }
    }
}
#[cfg(feature = "service-impl")]
impl From<&SalesPersonTO> for SalesPerson {
    fn from(sales_person: &SalesPersonTO) -> Self {
        Self {
            id: sales_person.id,
            name: sales_person.name.clone(),
            background_color: sales_person.background_color.clone(),
            is_paid: sales_person.is_paid,
            inactive: sales_person.inactive,
            deleted: sales_person.deleted,
            version: sales_person.version,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Serialize, Deserialize, ToSchema)]
pub enum DayOfWeekTO {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}
#[cfg(feature = "service-impl")]
impl From<shifty_utils::DayOfWeek> for DayOfWeekTO {
    fn from(day_of_week: shifty_utils::DayOfWeek) -> Self {
        match day_of_week {
            shifty_utils::DayOfWeek::Monday => Self::Monday,
            shifty_utils::DayOfWeek::Tuesday => Self::Tuesday,
            shifty_utils::DayOfWeek::Wednesday => Self::Wednesday,
            shifty_utils::DayOfWeek::Thursday => Self::Thursday,
            shifty_utils::DayOfWeek::Friday => Self::Friday,
            shifty_utils::DayOfWeek::Saturday => Self::Saturday,
            shifty_utils::DayOfWeek::Sunday => Self::Sunday,
        }
    }
}
#[cfg(feature = "service-impl")]
impl From<DayOfWeekTO> for shifty_utils::DayOfWeek {
    fn from(day_of_week: DayOfWeekTO) -> Self {
        match day_of_week {
            DayOfWeekTO::Monday => Self::Monday,
            DayOfWeekTO::Tuesday => Self::Tuesday,
            DayOfWeekTO::Wednesday => Self::Wednesday,
            DayOfWeekTO::Thursday => Self::Thursday,
            DayOfWeekTO::Friday => Self::Friday,
            DayOfWeekTO::Saturday => Self::Saturday,
            DayOfWeekTO::Sunday => Self::Sunday,
        }
    }
}
impl From<Weekday> for DayOfWeekTO {
    fn from(weekday: Weekday) -> Self {
        match weekday {
            Weekday::Monday => DayOfWeekTO::Monday,
            Weekday::Tuesday => DayOfWeekTO::Tuesday,
            Weekday::Wednesday => DayOfWeekTO::Wednesday,
            Weekday::Thursday => DayOfWeekTO::Thursday,
            Weekday::Friday => DayOfWeekTO::Friday,
            Weekday::Saturday => DayOfWeekTO::Saturday,
            Weekday::Sunday => DayOfWeekTO::Sunday,
        }
    }
}
impl From<DayOfWeekTO> for Weekday {
    fn from(day_of_week: DayOfWeekTO) -> Self {
        match day_of_week {
            DayOfWeekTO::Monday => Weekday::Monday,
            DayOfWeekTO::Tuesday => Weekday::Tuesday,
            DayOfWeekTO::Wednesday => Weekday::Wednesday,
            DayOfWeekTO::Thursday => Weekday::Thursday,
            DayOfWeekTO::Friday => Weekday::Friday,
            DayOfWeekTO::Saturday => Weekday::Saturday,
            DayOfWeekTO::Sunday => Weekday::Sunday,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct SlotTO {
    #[serde(default)]
    pub id: Uuid,
    pub day_of_week: DayOfWeekTO,
    #[schema(value_type = String, format = "time")]
    pub from: time::Time,
    #[schema(value_type = String, format = "time")]
    pub to: time::Time,
    pub min_resources: u8,
    /// Phase 5 (D-10): optionales Limit für die Anzahl bezahlter
    /// Mitarbeiter:innen pro Slot/Woche. `None` = kein Limit (D-15).
    /// `#[serde(default)]` hält Backward-Compat für API-Konsumenten,
    /// die das Feld weglassen — sie erhalten implizit „kein Limit".
    #[serde(default)]
    pub max_paid_employees: Option<u8>,
    pub valid_from: time::Date,
    pub valid_to: Option<time::Date>,
    #[serde(default)]
    pub deleted: Option<time::PrimitiveDateTime>,
    #[serde(rename = "$version")]
    #[serde(default)]
    pub version: Uuid,
    #[serde(default)]
    pub shiftplan_id: Option<Uuid>,
}
#[cfg(feature = "service-impl")]
impl From<&service::slot::Slot> for SlotTO {
    fn from(slot: &service::slot::Slot) -> Self {
        Self {
            id: slot.id,
            day_of_week: slot.day_of_week.into(),
            from: slot.from,
            to: slot.to,
            min_resources: slot.min_resources,
            max_paid_employees: slot.max_paid_employees,
            valid_from: slot.valid_from,
            valid_to: slot.valid_to,
            deleted: slot.deleted,
            version: slot.version,
            shiftplan_id: slot.shiftplan_id,
        }
    }
}
#[cfg(feature = "service-impl")]
impl From<&SlotTO> for service::slot::Slot {
    fn from(slot: &SlotTO) -> Self {
        Self {
            id: slot.id,
            day_of_week: slot.day_of_week.into(),
            from: slot.from,
            to: slot.to,
            min_resources: slot.min_resources,
            max_paid_employees: slot.max_paid_employees,
            valid_from: slot.valid_from,
            valid_to: slot.valid_to,
            deleted: slot.deleted,
            version: slot.version,
            shiftplan_id: slot.shiftplan_id,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ShortEmployeeReportTO {
    pub sales_person: SalesPersonTO,
    pub balance_hours: f32,
    pub expected_hours: f32,
    pub dynamic_hours: f32,
    pub overall_hours: f32,
    // Phase 64 (PSOLL-01..PSOLL-04): feiertags-/abwesenheitsreduziertes
    // Vertrags-Soll fuer die PLANUNG — auch bei dynamischen Vertraegen > 0.
    // `#[serde(default)]` haelt die Wire-Kompat additiv: eine alte Antwort ohne
    // das Feld deserialisiert weiterhin (zu 0.0).
    #[serde(default)]
    pub planning_target_hours: f32,
    #[serde(default)]
    pub volunteer_hours: f32,
    // Phase 55 (HR-ALERT-01/03, 55-03): backend-berechneter Alert-Flag fuer den
    // freiwillige-Umbuchung-Banner + optionale id eines offenen pending-Batch.
    // `#[serde(default)]` haelt die Wire-Kompat additiv (Praezedenz VAA-04):
    // alte Clients/Payloads ohne die Felder deserialisieren zu false/None.
    #[serde(default)]
    pub has_pending_rebooking: bool,
    #[serde(default)]
    pub pending_rebooking_id: Option<Uuid>,
}

#[cfg(feature = "service-impl")]
impl From<&service::reporting::ShortEmployeeReport> for ShortEmployeeReportTO {
    fn from(report: &service::reporting::ShortEmployeeReport) -> Self {
        Self {
            sales_person: SalesPersonTO::from(report.sales_person.as_ref()),
            balance_hours: report.balance_hours,
            expected_hours: report.expected_hours,
            dynamic_hours: report.dynamic_hours,
            overall_hours: report.overall_hours,
            planning_target_hours: report.planning_target_hours,
            volunteer_hours: report.volunteer_hours,
            has_pending_rebooking: report.has_pending_rebooking,
            pending_rebooking_id: report.pending_rebooking_id,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ReportingCustomExtraHoursTO {
    pub id: Uuid,
    pub name: Arc<str>,
    pub hours: f32,
}

#[cfg(feature = "service-impl")]
impl From<&service::reporting::CustomExtraHours> for ReportingCustomExtraHoursTO {
    fn from(custom_hours: &service::reporting::CustomExtraHours) -> Self {
        Self {
            id: custom_hours.id,
            name: custom_hours.name.clone(),
            hours: custom_hours.hours,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub enum ExtraHoursReportCategoryTO {
    Shiftplan,
    ExtraWork,
    Vacation,
    SickLeave,
    Holiday,
    Unavailable,
    UnpaidLeave,
    VolunteerWork,
    Custom(Uuid),
}
#[cfg(feature = "service-impl")]
impl From<&service::reporting::ExtraHoursReportCategory> for ExtraHoursReportCategoryTO {
    fn from(category: &service::reporting::ExtraHoursReportCategory) -> Self {
        match category {
            service::reporting::ExtraHoursReportCategory::Shiftplan => Self::Shiftplan,
            service::reporting::ExtraHoursReportCategory::ExtraWork => Self::ExtraWork,
            service::reporting::ExtraHoursReportCategory::Vacation => Self::Vacation,
            service::reporting::ExtraHoursReportCategory::SickLeave => Self::SickLeave,
            service::reporting::ExtraHoursReportCategory::Holiday => Self::Holiday,
            service::reporting::ExtraHoursReportCategory::Unavailable => Self::Unavailable,
            service::reporting::ExtraHoursReportCategory::UnpaidLeave => Self::UnpaidLeave,
            service::reporting::ExtraHoursReportCategory::VolunteerWork => Self::VolunteerWork,
            service::reporting::ExtraHoursReportCategory::Custom(lazy) => Self::Custom(*lazy.key()),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct WorkingHoursDayTO {
    pub date: time::Date,
    pub hours: f32,
    pub category: ExtraHoursReportCategoryTO,
}
#[cfg(feature = "service-impl")]
impl From<&service::reporting::WorkingHoursDay> for WorkingHoursDayTO {
    fn from(day: &service::reporting::WorkingHoursDay) -> Self {
        Self {
            date: day.date,
            hours: day.hours,
            category: (&day.category).into(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct WorkingHoursReportTO {
    pub from: time::Date,
    pub to: time::Date,
    pub expected_hours: f32,
    pub dynamic_hours: f32,
    pub overall_hours: f32,
    pub balance: f32,

    pub days_per_week: u8,
    pub workdays_per_week: f32,

    pub shiftplan_hours: f32,
    pub extra_work_hours: f32,
    pub vacation_hours: f32,
    pub vacation_days: f32,
    pub sick_leave_hours: f32,
    pub sick_leave_days: f32,
    pub holiday_hours: f32,
    pub holiday_days: f32,
    pub unpaid_leave_hours: f32,
    pub absence_days: f32,
    #[serde(default)]
    pub volunteer_hours: f32,

    pub custom_extra_hours: Arc<[ReportingCustomExtraHoursTO]>,

    pub days: Arc<[WorkingHoursDayTO]>,
}

#[cfg(feature = "service-impl")]
impl From<&service::reporting::GroupedReportHours> for WorkingHoursReportTO {
    fn from(hours: &service::reporting::GroupedReportHours) -> Self {
        Self {
            from: hours.from.to_date(),
            to: hours.to.to_date(),
            expected_hours: hours.expected_hours,
            dynamic_hours: hours.dynamic_hours,
            overall_hours: hours.overall_hours,
            balance: hours.balance,
            days_per_week: hours.days_per_week,
            workdays_per_week: hours.workdays_per_week,
            shiftplan_hours: hours.shiftplan_hours,
            extra_work_hours: hours.extra_work_hours,
            vacation_hours: hours.vacation_hours,
            vacation_days: hours.vacation_days(),
            sick_leave_hours: hours.sick_leave_hours,
            sick_leave_days: hours.sick_leave_days(),
            holiday_hours: hours.holiday_hours,
            holiday_days: hours.holiday_days(),
            unpaid_leave_hours: hours.unpaid_leave_hours,
            absence_days: hours.absence_days(),
            volunteer_hours: hours.volunteer_hours,
            custom_extra_hours: hours
                .custom_extra_hours
                .iter()
                .map(ReportingCustomExtraHoursTO::from)
                .collect(),
            days: hours.days.iter().map(WorkingHoursDayTO::from).collect(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct EmployeeReportTO {
    pub sales_person: Arc<SalesPersonTO>,

    pub balance_hours: f32,
    pub overall_hours: f32,
    pub expected_hours: f32,
    pub dynamic_hours: f32,

    pub shiftplan_hours: f32,
    pub extra_work_hours: f32,
    pub vacation_hours: f32,
    pub sick_leave_hours: f32,
    pub holiday_hours: f32,
    pub unpaid_leave_hours: f32,
    #[serde(default)]
    pub volunteer_hours: f32,

    pub vacation_carryover: i32,
    pub vacation_days: f32,
    pub vacation_entitlement: f32,
    pub sick_leave_days: f32,
    pub holiday_days: f32,
    pub absence_days: f32,

    pub carryover_hours: f32,

    pub custom_extra_hours: Arc<[ReportingCustomExtraHoursTO]>,

    pub by_week: Arc<[WorkingHoursReportTO]>,
    pub by_month: Arc<[WorkingHoursReportTO]>,
}
#[cfg(feature = "service-impl")]
impl From<&service::reporting::EmployeeReport> for EmployeeReportTO {
    fn from(report: &service::reporting::EmployeeReport) -> Self {
        Self {
            sales_person: Arc::new(SalesPersonTO::from(report.sales_person.as_ref())),
            balance_hours: report.balance_hours,
            overall_hours: report.overall_hours,
            expected_hours: report.expected_hours,
            dynamic_hours: report.dynamic_hours,
            shiftplan_hours: report.shiftplan_hours,
            extra_work_hours: report.extra_work_hours,
            vacation_hours: report.vacation_hours,
            sick_leave_hours: report.sick_leave_hours,
            holiday_hours: report.holiday_hours,
            unpaid_leave_hours: report.unpaid_leave_hours,
            volunteer_hours: report.volunteer_hours,
            vacation_carryover: report.vacation_carryover,
            vacation_days: report.vacation_days,
            vacation_entitlement: report.vacation_entitlement,
            sick_leave_days: report.sick_leave_days,
            holiday_days: report.holiday_days,
            absence_days: report.absence_days,
            carryover_hours: report.carryover_hours,
            custom_extra_hours: report
                .custom_extra_hours
                .iter()
                .map(ReportingCustomExtraHoursTO::from)
                .collect(),
            by_week: report
                .by_week
                .iter()
                .map(WorkingHoursReportTO::from)
                .collect(),
            by_month: report
                .by_month
                .iter()
                .map(WorkingHoursReportTO::from)
                .collect(),
        }
    }
}

/// DTO for the A-22-1 average worked hours per week statistic (Phase 22 / STAT-02).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct EmployeeWeeklyStatisticsTO {
    /// Average worked hours per week (overall_hours + volunteer_hours), excluding
    /// fully-absent weeks from the denominator.
    pub average_worked_hours_per_week: f32,
    /// Number of ISO weeks included in the average (denominator).
    pub included_weeks: u32,
    /// Total worked hours across all included weeks (numerator).
    pub total_worked_hours: f32,
}

#[cfg(feature = "service-impl")]
impl From<&service::reporting::EmployeeWeeklyStatistics> for EmployeeWeeklyStatisticsTO {
    fn from(stats: &service::reporting::EmployeeWeeklyStatistics) -> Self {
        Self {
            average_worked_hours_per_week: stats.average_worked_hours_per_week,
            included_weeks: stats.included_weeks,
            total_worked_hours: stats.total_worked_hours,
        }
    }
}

/// DTO for a single weekday entry in the RPT-01 attendance distribution (Phase 47).
///
/// Emitted as part of `EmployeeAttendanceStatisticsTO::attendance_by_weekday`. The
/// server guarantees exactly 7 entries ordered Monday..Sunday.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct WeekdayAttendanceTO {
    /// Weekday this row describes.
    pub weekday: DayOfWeekTO,
    /// Number of DISTINCT calendar dates on this weekday that count as an
    /// attendance day (category in {Shiftplan, ExtraWork, VolunteerWork} with hours > 0).
    pub count: u32,
    /// `count / counted_calendar_weeks`, clamped to `0.0..=1.0` and rounded to two
    /// decimals. When `counted_calendar_weeks == 0`, this is `0.0`.
    pub share: f32,
    /// v2.2.1: sum of worked hours on this weekday within the report range
    /// (same category filter as `count`). Always >= 0.0.
    #[serde(default)]
    pub hours: f32,
    /// v2.2.1: `hours / total_hours` across all seven weekdays, rounded to two
    /// decimals. Sum over Mon..Sun is 1.0 when total_hours > 0, else 0.0.
    #[serde(default)]
    pub share_of_hours: f32,
}

/// DTO for the RPT-01 per-weekday attendance-day distribution (Phase 47).
///
/// HR-gated, range-aware read aggregate over the displayed report range (D-AVG-04). Served
/// by `GET /report/{id}/attendance-statistics`; for non-flexible employees the whole DTO is
/// omitted (JSON `null`) via the service returning `None` (D-AVG-05). No persistence, no
/// snapshot bump (RPT-03).
///
/// Length invariant: `attendance_by_weekday` is ALWAYS length 7, ordered Monday..Sunday.
/// A `Vec` is used instead of `[T; 7]` because utoipa `ToSchema` support for fixed-size
/// arrays is fragile — the invariant is documented and enforced by the server.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct EmployeeAttendanceStatisticsTO {
    /// Per-weekday attendance-day distribution. Always length 7, ordered Monday..Sunday.
    pub attendance_by_weekday: Vec<WeekdayAttendanceTO>,
    /// Number of calendar weeks counted in the denominator for `share`.
    pub counted_calendar_weeks: u32,
}

#[cfg(feature = "service-impl")]
impl From<&service::reporting::EmployeeAttendanceStatistics> for EmployeeAttendanceStatisticsTO {
    fn from(stats: &service::reporting::EmployeeAttendanceStatistics) -> Self {
        Self {
            attendance_by_weekday: stats
                .attendance_by_weekday
                .iter()
                .map(|s| WeekdayAttendanceTO {
                    weekday: DayOfWeekTO::from(s.weekday),
                    count: s.count,
                    share: s.share,
                    hours: s.hours,
                    share_of_hours: s.share_of_hours,
                })
                .collect(),
            counted_calendar_weeks: stats.counted_calendar_weeks,
        }
    }
}

/// Phase 54 (VOL-STAT-01 / VOL-ACCT-01/02): HR-Only Freiwillig-Stunden-Konto pro
/// SalesPerson und ISO-Jahr.
///
/// Alle Felder sind `Option<...>` und bei Non-HR-Zugriff `None`
/// (API-Level-Redaktion, Praezedenz VAC-OFFSET-01 v1.8 — kein 403). Der
/// Service (`VoluntaryStatsService`) liefert bei Non-HR bereits ein
/// `VoluntaryStats` mit lauter `None`-Feldern; der Handler leitet 1:1 durch.
///
/// - F1 = `ist_per_contract_week` = `ist_total / contract_weeks`
/// - F2-Soll = `soll_total` = Σ (committed_voluntary × Wochen-in-Kraft) pro-rata
/// - F2-Delta = `delta` = `ist_total − soll_total`
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct VoluntaryStatsTO {
    /// F1: Ø Freiwillig-Stunden pro Vertragswoche (`ist_total / contract_weeks`).
    #[serde(default)]
    pub ist_per_contract_week: Option<f32>,
    /// F2-Ist: absolute Summe der Manual-VolunteerWork-Hours im Jahr.
    #[serde(default)]
    pub ist_total: Option<f32>,
    /// F2-Soll: Σ `committed_voluntary` × Wochen-in-Kraft (pro-rata ueber ISO-Wochen).
    #[serde(default)]
    pub soll_total: Option<f32>,
    /// F2-Delta = `ist_total − soll_total`.
    #[serde(default)]
    pub delta: Option<f32>,
    /// Nenner fuer F1: Anzahl Vertragswochen mit gueltiger `EmployeeWorkDetails`-Row
    /// (`expected_hours == 0` zaehlt MIT, D-F1-01).
    #[serde(default)]
    pub contract_weeks: Option<u32>,
    /// Erfuellungsgrad `ist_total / soll_total * 100` in Prozent. `None`, wenn
    /// `soll_total ~= 0` (keine Freiwilligen-Zusage im Range).
    #[serde(default)]
    pub ist_per_soll_pct: Option<f32>,
}

#[cfg(feature = "service-impl")]
impl From<&service::voluntary_stats::VoluntaryStats> for VoluntaryStatsTO {
    fn from(stats: &service::voluntary_stats::VoluntaryStats) -> Self {
        Self {
            ist_per_contract_week: stats.ist_per_contract_week,
            ist_total: stats.ist_total,
            soll_total: stats.soll_total,
            delta: stats.delta,
            contract_weeks: stats.contract_weeks,
            ist_per_soll_pct: stats.ist_per_soll_pct,
        }
    }
}

/// Eine Zeile der Freiwilligen-Uebersicht (VOL-LIST-01) — Transport fuer
/// `GET /report/volunteers/week/{year}/{calendar_week}`.
///
/// Traegt bewusst **keine** bezahlten Bilanzgroessen (`balance_hours`,
/// `expected_hours`): fuer eine Person mit `expected_hours == 0` sind die
/// strukturell 0 und in der Tabelle nur irrefuehrend.
///
/// Die `stats`-Felder sind alle `Option`, weil `VoluntaryStatsTO` von der
/// per-Person-Route geteilt wird, wo Non-HR redigiert wird. Auf DIESER Route
/// sind sie immer gesetzt — wer nicht darf, bekommt 403 statt einer Liste
/// aus `None`-Zeilen (sonst wuerden die Namen der Freiwilligen weiterhin
/// durchsickern).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct VolunteerStatsEntryTO {
    pub sales_person: SalesPersonTO,
    /// Zugesagte freiwillige Stunden im Zeitraum, ungekuerzt.
    pub committed_hours: f32,
    /// Eingetragene (automatisch berechnete) freiwillige Stunden im Zeitraum.
    pub entered_hours: f32,
    /// `entered_hours / committed_hours * 100`; `None` ohne Zusage.
    pub fulfillment_pct: Option<f32>,
}

#[cfg(feature = "service-impl")]
impl From<&service::voluntary_stats::VolunteerStatsEntry> for VolunteerStatsEntryTO {
    fn from(entry: &service::voluntary_stats::VolunteerStatsEntry) -> Self {
        Self {
            sales_person: SalesPersonTO::from(entry.sales_person.as_ref()),
            committed_hours: entry.committed_hours,
            entered_hours: entry.entered_hours,
            fulfillment_pct: entry.fulfillment_pct,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EmployeeWorkDetailsTO {
    #[serde(default)]
    pub id: Uuid,
    pub sales_person_id: Uuid,
    pub expected_hours: f32,
    pub from_day_of_week: DayOfWeekTO,
    pub from_calendar_week: u8,
    pub from_year: u32,
    pub to_day_of_week: DayOfWeekTO,
    pub to_calendar_week: u8,
    pub to_year: u32,
    pub workdays_per_week: u8,
    pub is_dynamic: bool,
    #[serde(default)]
    pub cap_planned_hours_to_expected: bool,
    #[serde(default)]
    pub committed_voluntary: f32,

    pub monday: bool,
    pub tuesday: bool,
    pub wednesday: bool,
    pub thursday: bool,
    pub friday: bool,
    pub saturday: bool,
    pub sunday: bool,

    pub vacation_days: u8,

    pub days_per_week: u8,
    pub hours_per_day: f32,
    pub hours_per_holiday: f32,

    #[serde(default)]
    pub created: Option<time::PrimitiveDateTime>,
    #[serde(default)]
    pub deleted: Option<time::PrimitiveDateTime>,
    #[serde(rename = "$version")]
    #[serde(default)]
    pub version: Uuid,
}
#[cfg(feature = "service-impl")]
impl From<&service::employee_work_details::EmployeeWorkDetails> for EmployeeWorkDetailsTO {
    fn from(working_hours: &service::employee_work_details::EmployeeWorkDetails) -> Self {
        Self {
            id: working_hours.id,
            sales_person_id: working_hours.sales_person_id,
            expected_hours: working_hours.expected_hours,
            from_day_of_week: working_hours.from_day_of_week.into(),
            from_calendar_week: working_hours.from_calendar_week,
            from_year: working_hours.from_year,
            to_day_of_week: working_hours.to_day_of_week.into(),
            to_calendar_week: working_hours.to_calendar_week,
            to_year: working_hours.to_year,
            workdays_per_week: working_hours.workdays_per_week,
            is_dynamic: working_hours.is_dynamic,
            cap_planned_hours_to_expected: working_hours.cap_planned_hours_to_expected,
            committed_voluntary: working_hours.committed_voluntary,

            monday: working_hours.monday,
            tuesday: working_hours.tuesday,
            wednesday: working_hours.wednesday,
            thursday: working_hours.thursday,
            friday: working_hours.friday,
            saturday: working_hours.saturday,
            sunday: working_hours.sunday,

            vacation_days: working_hours.vacation_days,

            days_per_week: working_hours.potential_days_per_week(),
            hours_per_day: working_hours.hours_per_day(),
            hours_per_holiday: working_hours.holiday_hours(),

            created: working_hours.created,
            deleted: working_hours.deleted,
            version: working_hours.version,
        }
    }
}

#[cfg(feature = "service-impl")]
impl From<&EmployeeWorkDetailsTO> for service::employee_work_details::EmployeeWorkDetails {
    fn from(working_hours: &EmployeeWorkDetailsTO) -> Self {
        Self {
            id: working_hours.id,
            sales_person_id: working_hours.sales_person_id,
            expected_hours: working_hours.expected_hours,
            from_day_of_week: working_hours.from_day_of_week.into(),
            from_calendar_week: working_hours.from_calendar_week,
            from_year: working_hours.from_year,
            to_day_of_week: working_hours.to_day_of_week.into(),
            to_calendar_week: working_hours.to_calendar_week,
            to_year: working_hours.to_year,
            workdays_per_week: working_hours.workdays_per_week,
            is_dynamic: working_hours.is_dynamic,
            cap_planned_hours_to_expected: working_hours.cap_planned_hours_to_expected,
            committed_voluntary: working_hours.committed_voluntary,

            monday: working_hours.monday,
            tuesday: working_hours.tuesday,
            wednesday: working_hours.wednesday,
            thursday: working_hours.thursday,
            friday: working_hours.friday,
            saturday: working_hours.saturday,
            sunday: working_hours.sunday,

            vacation_days: working_hours.vacation_days,

            created: working_hours.created,
            deleted: working_hours.deleted,
            version: working_hours.version,
        }
    }
}

#[derive(Copy, Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash, ToSchema)]
pub enum ExtraHoursCategoryTO {
    ExtraWork,
    Vacation,
    SickLeave,
    Holiday,
    Unavailable,
    UnpaidLeave,
    VolunteerWork,
    Custom(Uuid),
}
#[cfg(feature = "service-impl")]
impl From<&service::extra_hours::ExtraHoursCategory> for ExtraHoursCategoryTO {
    fn from(category: &service::extra_hours::ExtraHoursCategory) -> Self {
        match category {
            service::extra_hours::ExtraHoursCategory::ExtraWork => Self::ExtraWork,
            service::extra_hours::ExtraHoursCategory::Vacation => Self::Vacation,
            service::extra_hours::ExtraHoursCategory::SickLeave => Self::SickLeave,
            service::extra_hours::ExtraHoursCategory::Holiday => Self::Holiday,
            service::extra_hours::ExtraHoursCategory::Unavailable => Self::Unavailable,
            service::extra_hours::ExtraHoursCategory::UnpaidLeave => Self::UnpaidLeave,
            service::extra_hours::ExtraHoursCategory::VolunteerWork => Self::VolunteerWork,
            service::extra_hours::ExtraHoursCategory::CustomExtraHours(lazy) => {
                Self::Custom(*lazy.key())
            }
        }
    }
}
#[cfg(feature = "service-impl")]
impl From<&ExtraHoursCategoryTO> for service::extra_hours::ExtraHoursCategory {
    fn from(category: &ExtraHoursCategoryTO) -> Self {
        match category {
            ExtraHoursCategoryTO::ExtraWork => Self::ExtraWork,
            ExtraHoursCategoryTO::Vacation => Self::Vacation,
            ExtraHoursCategoryTO::SickLeave => Self::SickLeave,
            ExtraHoursCategoryTO::Holiday => Self::Holiday,
            ExtraHoursCategoryTO::Unavailable => Self::Unavailable,
            ExtraHoursCategoryTO::UnpaidLeave => Self::UnpaidLeave,
            ExtraHoursCategoryTO::VolunteerWork => Self::VolunteerWork,
            ExtraHoursCategoryTO::Custom(id) => Self::CustomExtraHours(LazyLoad::new(*id)),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct ExtraHoursTO {
    #[serde(default)]
    pub id: Uuid,
    pub sales_person_id: Uuid,
    pub amount: f32,
    pub category: ExtraHoursCategoryTO,
    pub description: Arc<str>,
    pub date_time: time::PrimitiveDateTime,
    #[serde(default)]
    pub created: Option<time::PrimitiveDateTime>,
    #[serde(default)]
    pub deleted: Option<time::PrimitiveDateTime>,
    #[serde(rename = "$version")]
    #[serde(default)]
    pub version: Uuid,
}
#[cfg(feature = "service-impl")]
impl From<&service::extra_hours::ExtraHours> for ExtraHoursTO {
    fn from(extra_hours: &service::extra_hours::ExtraHours) -> Self {
        Self {
            id: extra_hours.id,
            sales_person_id: extra_hours.sales_person_id,
            amount: extra_hours.amount,
            category: (&extra_hours.category).into(),
            description: extra_hours.description.clone(),
            date_time: extra_hours.date_time,
            created: extra_hours.created,
            deleted: extra_hours.deleted,
            version: extra_hours.version,
        }
    }
}
#[cfg(feature = "service-impl")]
impl From<&ExtraHoursTO> for service::extra_hours::ExtraHours {
    fn from(extra_hours: &ExtraHoursTO) -> Self {
        Self {
            id: extra_hours.id,
            sales_person_id: extra_hours.sales_person_id,
            amount: extra_hours.amount,
            category: (&extra_hours.category).into(),
            description: extra_hours.description.clone(),
            date_time: extra_hours.date_time,
            created: extra_hours.created,
            deleted: extra_hours.deleted,
            version: extra_hours.version,
            // Phase 54 (D-54-DM-02): Frontend-erzeugte ExtraHours sind immer
            // manuell (Rebooking-Schreiber leben ausschliesslich im Backend
            // ab Phase 55). Kein DTO-Feld noetig.
            source: service::extra_hours::ExtraHoursSource::Manual,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct SalesPersonUnavailableTO {
    #[serde(default)]
    pub id: Uuid,
    pub sales_person_id: Uuid,
    pub year: u32,
    pub calendar_week: u8,
    pub day_of_week: DayOfWeekTO,
    #[serde(default)]
    pub created: Option<time::PrimitiveDateTime>,
    #[serde(default)]
    pub deleted: Option<time::PrimitiveDateTime>,
    #[serde(rename = "$version")]
    #[serde(default)]
    pub version: Uuid,
}
#[cfg(feature = "service-impl")]
impl From<&service::sales_person_unavailable::SalesPersonUnavailable> for SalesPersonUnavailableTO {
    fn from(unavailable: &service::sales_person_unavailable::SalesPersonUnavailable) -> Self {
        Self {
            id: unavailable.id,
            sales_person_id: unavailable.sales_person_id,
            year: unavailable.year,
            calendar_week: unavailable.calendar_week,
            day_of_week: unavailable.day_of_week.into(),
            created: unavailable.created,
            deleted: unavailable.deleted,
            version: unavailable.version,
        }
    }
}
#[cfg(feature = "service-impl")]
impl From<&SalesPersonUnavailableTO> for service::sales_person_unavailable::SalesPersonUnavailable {
    fn from(unavailable: &SalesPersonUnavailableTO) -> Self {
        Self {
            id: unavailable.id,
            sales_person_id: unavailable.sales_person_id,
            year: unavailable.year,
            calendar_week: unavailable.calendar_week,
            day_of_week: unavailable.day_of_week.into(),
            created: unavailable.created,
            deleted: unavailable.deleted,
            version: unavailable.version,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BookingConflictTO {
    pub booking: BookingTO,
    pub slot: Arc<SlotTO>,
    pub sales_person: Arc<SalesPersonTO>,
}

#[cfg(feature = "service-impl")]
impl From<&BookingInformation> for BookingConflictTO {
    fn from(booking_conflict: &BookingInformation) -> BookingConflictTO {
        BookingConflictTO {
            booking: (&booking_conflict.booking).into(),
            slot: Arc::new(SlotTO::from(&*booking_conflict.slot)),
            sales_person: Arc::new(SalesPersonTO::from(&*booking_conflict.sales_person)),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct WorkingHoursPerSalesPersonTO {
    pub sales_person_id: Uuid,
    pub sales_person_name: Arc<str>,
    pub available_hours: f32,
    pub absence_hours: f32,
    pub vacation_hours: f32,
    pub sick_leave_hours: f32,
    pub holiday_hours: f32,
    pub unavailable_hours: f32,
    pub custom_absence_hours: Arc<[ReportingCustomExtraHoursTO]>,
}
#[cfg(feature = "service-impl")]
impl From<&WorkingHoursPerSalesPerson> for WorkingHoursPerSalesPersonTO {
    fn from(working_hours_per_sales_person: &WorkingHoursPerSalesPerson) -> Self {
        Self {
            sales_person_id: working_hours_per_sales_person.sales_person_id,
            sales_person_name: working_hours_per_sales_person.sales_person_name.clone(),
            available_hours: working_hours_per_sales_person.available_hours,
            absence_hours: working_hours_per_sales_person.absence_hours,
            vacation_hours: working_hours_per_sales_person.vacation_hours,
            sick_leave_hours: working_hours_per_sales_person.sick_leave_hours,
            holiday_hours: working_hours_per_sales_person.holiday_hours,
            unavailable_hours: working_hours_per_sales_person.unavailable_hours,
            custom_absence_hours: working_hours_per_sales_person
                .custom_absence_hours
                .iter()
                .map(ReportingCustomExtraHoursTO::from)
                .collect::<Vec<_>>()
                .into(),
        }
    }
}

/// Freiwilligen-Absence-DTO fuer die Jahresansicht (VAA-01, D-53-01).
///
/// Traeger fuer die pro-Woche gefuellten Freiwilligen-Absencen im
/// `WeeklySummaryTO.sales_person_absences`-Feld. Plan 02 fuellt die Liste
/// im Backend-Assembly; Plan 03 konsumiert sie im FE-Union-Merge.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct SalesPersonAbsenceTO {
    pub sales_person_id: Uuid,
    pub name: Arc<str>,
    pub hours: f32,
}
#[cfg(feature = "service-impl")]
impl From<&SalesPersonAbsence> for SalesPersonAbsenceTO {
    fn from(sales_person_absence: &SalesPersonAbsence) -> Self {
        Self {
            sales_person_id: sales_person_absence.sales_person_id,
            name: sales_person_absence.name.clone(),
            hours: sales_person_absence.hours,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WeeklySummaryTO {
    pub year: u32,
    pub week: u8,
    pub overall_available_hours: f32,
    pub required_hours: f32,
    pub paid_hours: f32,
    pub volunteer_hours: f32,
    #[serde(default)]
    pub committed_voluntary_hours: f32,
    pub monday_available_hours: f32,
    pub tuesday_available_hours: f32,
    pub wednesday_available_hours: f32,
    pub thursday_available_hours: f32,
    pub friday_available_hours: f32,
    pub saturday_available_hours: f32,
    pub sunday_available_hours: f32,
    pub working_hours_per_sales_person: Arc<[WorkingHoursPerSalesPersonTO]>,
    /// Freiwilligen-Absencen der Woche (VAA-01, D-53-01). `#[serde(default)]`
    /// haelt Legacy-JSON-Responses ohne dieses Feld wire-kompatibel
    /// (Pitfall-3-Guard, Praezedenz: committed_voluntary_hours oben).
    #[serde(default)]
    pub sales_person_absences: Arc<[SalesPersonAbsenceTO]>,
}
#[cfg(feature = "service-impl")]
impl From<&WeeklySummary> for WeeklySummaryTO {
    fn from(weekly_summary: &WeeklySummary) -> Self {
        Self {
            year: weekly_summary.year,
            week: weekly_summary.week,
            overall_available_hours: weekly_summary.overall_available_hours,
            required_hours: weekly_summary.required_hours,
            paid_hours: weekly_summary.paid_hours,
            volunteer_hours: weekly_summary.volunteer_hours,
            committed_voluntary_hours: weekly_summary.committed_voluntary_hours,
            monday_available_hours: weekly_summary.monday_available_hours,
            tuesday_available_hours: weekly_summary.tuesday_available_hours,
            wednesday_available_hours: weekly_summary.wednesday_available_hours,
            thursday_available_hours: weekly_summary.thursday_available_hours,
            friday_available_hours: weekly_summary.friday_available_hours,
            saturday_available_hours: weekly_summary.saturday_available_hours,
            sunday_available_hours: weekly_summary.sunday_available_hours,
            working_hours_per_sales_person: weekly_summary
                .working_hours_per_sales_person
                .iter()
                .map(|working_hours_per_sales_person| {
                    WorkingHoursPerSalesPersonTO::from(working_hours_per_sales_person)
                })
                .collect::<Vec<_>>()
                .into(),
            sales_person_absences: weekly_summary
                .sales_person_absences
                .iter()
                .map(SalesPersonAbsenceTO::from)
                .collect::<Vec<_>>()
                .into(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
pub enum SpecialDayTypeTO {
    Holiday,
    ShortDay,
}
#[cfg(feature = "service-impl")]
impl From<&service::special_days::SpecialDayType> for SpecialDayTypeTO {
    fn from(day_type: &service::special_days::SpecialDayType) -> Self {
        match day_type {
            service::special_days::SpecialDayType::Holiday => Self::Holiday,
            service::special_days::SpecialDayType::ShortDay => Self::ShortDay,
        }
    }
}
#[cfg(feature = "service-impl")]
impl From<&SpecialDayTypeTO> for service::special_days::SpecialDayType {
    fn from(day_type: &SpecialDayTypeTO) -> Self {
        match day_type {
            SpecialDayTypeTO::Holiday => Self::Holiday,
            SpecialDayTypeTO::ShortDay => Self::ShortDay,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ShiftplanBookingTO {
    pub booking: BookingTO,
    pub sales_person: Arc<SalesPersonTO>,
    pub self_added: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ShiftplanSlotTO {
    pub slot: SlotTO,
    pub bookings: Vec<ShiftplanBookingTO>,
    /// Phase 5 (D-09): Wire-Mirror von
    /// `service::shiftplan::ShiftplanSlot.current_paid_count`. Live-Count
    /// der Bookings im Slot (für die View-Woche), deren Sales Person
    /// `is_paid == true` hat (D-04). Soft-deleted Bookings/Sales Persons
    /// sind upstream gefiltert; Absence-Status zählt nicht (D-05). Immer
    /// populated, unabhängig von `slot.max_paid_employees`.
    pub current_paid_count: u8,
    /// Phase 51 (D-51-09): view-layer effective end time for the slot.
    /// Equals `slot.to` unless the day is a ShortDay AND the D-51-07 stichtag
    /// gate is active — then `min(slot.to, cutoff)`.
    /// `slot.to` bleibt roh (SlotTO ist bidirektional via POST/PUT `/slot`);
    /// die geclippte Zeit lebt ausschließlich am Wrapper. FE-Loader rendert
    /// Slots immer mit `effective_to` als End-Zeit (D-51-04: keine visuelle
    /// Zusatz-Markierung, die kürzere Zelle IST die Markierung).
    #[schema(value_type = String, format = "time")]
    pub effective_to: time::Time,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ShiftplanDayTO {
    pub day_of_week: DayOfWeekTO,
    pub slots: Vec<ShiftplanSlotTO>,
    /// Phase-3-Marker — gesetzt nur durch die per-sales-person-Sicht
    /// (`get_shiftplan_*_for_sales_person`). Globale Schichtplan-Endpunkte
    /// lassen das Feld immer `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unavailable: Option<UnavailabilityMarkerTO>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ShiftplanWeekTO {
    pub year: u32,
    pub calendar_week: u8,
    pub days: Vec<ShiftplanDayTO>,
}

#[cfg(feature = "service-impl")]
impl From<&service::shiftplan::ShiftplanBooking> for ShiftplanBookingTO {
    fn from(booking: &service::shiftplan::ShiftplanBooking) -> Self {
        Self {
            booking: (&booking.booking).into(),
            sales_person: Arc::new((&booking.sales_person).into()),
            self_added: booking.self_added,
        }
    }
}

#[cfg(feature = "service-impl")]
impl From<&service::shiftplan::ShiftplanSlot> for ShiftplanSlotTO {
    fn from(slot: &service::shiftplan::ShiftplanSlot) -> Self {
        Self {
            slot: (&slot.slot).into(),
            bookings: slot.bookings.iter().map(Into::into).collect(),
            current_paid_count: slot.current_paid_count,
            effective_to: slot.effective_to,
        }
    }
}

#[cfg(feature = "service-impl")]
impl From<&service::shiftplan::ShiftplanDay> for ShiftplanDayTO {
    fn from(day: &service::shiftplan::ShiftplanDay) -> Self {
        Self {
            day_of_week: day.day_of_week.into(),
            slots: day.slots.iter().map(Into::into).collect(),
            unavailable: day.unavailable.as_ref().map(UnavailabilityMarkerTO::from),
        }
    }
}

#[cfg(feature = "service-impl")]
impl From<&service::shiftplan::ShiftplanWeek> for ShiftplanWeekTO {
    fn from(week: &service::shiftplan::ShiftplanWeek) -> Self {
        Self {
            year: week.year,
            calendar_week: week.calendar_week,
            days: week.days.iter().map(Into::into).collect(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct PlanDayViewTO {
    pub shiftplan: ShiftplanTO,
    pub slots: Vec<ShiftplanSlotTO>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ShiftplanDayAggregateTO {
    pub year: u32,
    pub calendar_week: u8,
    pub day_of_week: DayOfWeekTO,
    pub plans: Vec<PlanDayViewTO>,
}

#[cfg(feature = "service-impl")]
impl From<&service::shiftplan::PlanDayView> for PlanDayViewTO {
    fn from(plan: &service::shiftplan::PlanDayView) -> Self {
        Self {
            shiftplan: (&plan.shiftplan).into(),
            slots: plan.slots.iter().map(Into::into).collect(),
        }
    }
}

#[cfg(feature = "service-impl")]
impl From<&service::shiftplan::ShiftplanDayAggregate> for ShiftplanDayAggregateTO {
    fn from(agg: &service::shiftplan::ShiftplanDayAggregate) -> Self {
        Self {
            year: agg.year,
            calendar_week: agg.calendar_week,
            day_of_week: agg.day_of_week.into(),
            plans: agg.plans.iter().map(Into::into).collect(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct SpecialDayTO {
    #[serde(default)]
    pub id: Uuid,
    pub year: u32,
    pub calendar_week: u8,
    pub day_of_week: DayOfWeekTO,
    pub day_type: SpecialDayTypeTO,
    #[schema(value_type = Option<String>, format = "time")]
    pub time_of_day: Option<time::Time>,
    #[serde(default)]
    #[schema(value_type = Option<String>, format = "date-time")]
    pub created: Option<time::PrimitiveDateTime>,
    #[serde(default)]
    #[schema(value_type = Option<String>, format = "date-time")]
    pub deleted: Option<time::PrimitiveDateTime>,
    #[serde(rename = "$version")]
    #[serde(default)]
    pub version: Uuid,
}
#[cfg(feature = "service-impl")]
impl From<&service::special_days::SpecialDay> for SpecialDayTO {
    fn from(special_day: &service::special_days::SpecialDay) -> Self {
        Self {
            id: special_day.id,
            year: special_day.year,
            calendar_week: special_day.calendar_week,
            day_of_week: special_day.day_of_week.into(),
            day_type: (&special_day.day_type).into(),
            time_of_day: special_day.time_of_day,
            created: special_day.created,
            deleted: special_day.deleted,
            version: special_day.version,
        }
    }
}
#[cfg(feature = "service-impl")]
impl From<&SpecialDayTO> for service::special_days::SpecialDay {
    fn from(special_day: &SpecialDayTO) -> Self {
        Self {
            id: special_day.id,
            year: special_day.year,
            calendar_week: special_day.calendar_week,
            day_of_week: special_day.day_of_week.into(),
            day_type: (&special_day.day_type).into(),
            time_of_day: special_day.time_of_day,
            created: special_day.created,
            deleted: special_day.deleted,
            version: special_day.version,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VacationPayloadTO {
    pub sales_person_id: Uuid,
    pub from: time::Date,
    pub to: time::Date,
    pub description: Arc<str>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct CustomExtraHoursTO {
    #[serde(default)]
    pub id: Uuid,
    pub name: Arc<str>,
    pub description: Option<Arc<str>>,
    pub modifies_balance: bool,
    pub assigned_sales_person_ids: Arc<[Uuid]>,
    #[serde(default)]
    pub created: Option<PrimitiveDateTime>,
    #[serde(default)]
    pub deleted: Option<PrimitiveDateTime>,
    #[serde(rename = "$version")]
    #[serde(default)]
    pub version: Uuid,
}

#[cfg(feature = "service-impl")]
impl From<&service::custom_extra_hours::CustomExtraHours> for CustomExtraHoursTO {
    fn from(entity: &service::custom_extra_hours::CustomExtraHours) -> Self {
        Self {
            id: entity.id,
            name: entity.name.clone(),
            description: entity.description.clone(),
            modifies_balance: entity.modifies_balance,
            assigned_sales_person_ids: entity.assigned_sales_person_ids.clone(),
            created: entity.created,
            deleted: entity.deleted,
            version: entity.version,
        }
    }
}
#[cfg(feature = "service-impl")]
derive_from_reference!(
    service::custom_extra_hours::CustomExtraHours,
    CustomExtraHoursTO
);

#[cfg(feature = "service-impl")]
impl From<&CustomExtraHoursTO> for service::custom_extra_hours::CustomExtraHours {
    fn from(entity: &CustomExtraHoursTO) -> Self {
        Self {
            id: entity.id,
            name: entity.name.clone(),
            description: entity.description.clone(),
            modifies_balance: entity.modifies_balance,
            assigned_sales_person_ids: entity.assigned_sales_person_ids.clone(),
            created: entity.created,
            deleted: entity.deleted,
            version: entity.version,
        }
    }
}
#[cfg(feature = "service-impl")]
derive_from_reference!(
    CustomExtraHoursTO,
    service::custom_extra_hours::CustomExtraHours
);

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct WeekMessageTO {
    #[serde(default)]
    pub id: Uuid,
    pub year: u32,
    pub calendar_week: u8,
    pub message: Arc<str>,
    #[serde(default)]
    pub created: Option<PrimitiveDateTime>,
    #[serde(default)]
    pub deleted: Option<PrimitiveDateTime>,
    #[serde(rename = "$version")]
    #[serde(default)]
    pub version: Uuid,
}

#[cfg(feature = "service-impl")]
impl From<&service::week_message::WeekMessage> for WeekMessageTO {
    fn from(entity: &service::week_message::WeekMessage) -> Self {
        Self {
            id: entity.id,
            year: entity.year,
            calendar_week: entity.calendar_week,
            message: entity.message.clone(),
            created: entity.created,
            deleted: entity.deleted,
            version: entity.version,
        }
    }
}

#[cfg(feature = "service-impl")]
impl From<&WeekMessageTO> for service::week_message::WeekMessage {
    fn from(entity: &WeekMessageTO) -> Self {
        Self {
            id: entity.id,
            year: entity.year,
            calendar_week: entity.calendar_week,
            message: entity.message.clone(),
            created: entity.created,
            deleted: entity.deleted,
            version: entity.version,
        }
    }
}

/// Wire-level KW status kind. Mirrors `service::week_status::WeekStatus` including
/// the fourth `Unset` variant (row-absence, D-39-04). Named `Unset`, never `None`
/// (D-39-03).
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum WeekStatusKindTO {
    Unset,
    InPlanning,
    Planned,
    Locked,
}

/// Slim KW status DTO. The frontend always sends year + calendar_week + status;
/// the service keeps id/version internally (no id-based endpoint, RESEARCH §1).
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct WeekStatusTO {
    pub year: u32,
    pub calendar_week: u8,
    pub status: WeekStatusKindTO,
}

#[cfg(feature = "service-impl")]
impl From<&service::week_status::WeekStatus> for WeekStatusKindTO {
    fn from(status: &service::week_status::WeekStatus) -> Self {
        match status {
            service::week_status::WeekStatus::Unset => WeekStatusKindTO::Unset,
            service::week_status::WeekStatus::InPlanning => WeekStatusKindTO::InPlanning,
            service::week_status::WeekStatus::Planned => WeekStatusKindTO::Planned,
            service::week_status::WeekStatus::Locked => WeekStatusKindTO::Locked,
        }
    }
}

#[cfg(feature = "service-impl")]
impl From<&WeekStatusKindTO> for service::week_status::WeekStatus {
    fn from(status: &WeekStatusKindTO) -> Self {
        match status {
            WeekStatusKindTO::Unset => service::week_status::WeekStatus::Unset,
            WeekStatusKindTO::InPlanning => service::week_status::WeekStatus::InPlanning,
            WeekStatusKindTO::Planned => service::week_status::WeekStatus::Planned,
            WeekStatusKindTO::Locked => service::week_status::WeekStatus::Locked,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct BillingPeriodValueTO {
    pub value_delta: f32,
    pub value_ytd_from: f32,
    pub value_ytd_to: f32,
    pub value_full_year: f32,
}

#[cfg(feature = "service-impl")]
impl From<&service::billing_period::BillingPeriodValue> for BillingPeriodValueTO {
    fn from(value: &service::billing_period::BillingPeriodValue) -> Self {
        Self {
            value_delta: value.value_delta,
            value_ytd_from: value.value_ytd_from,
            value_ytd_to: value.value_ytd_to,
            value_full_year: value.value_full_year,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct BillingPeriodSalesPersonTO {
    pub id: Uuid,
    pub sales_person_id: Uuid,
    pub values: std::collections::BTreeMap<String, BillingPeriodValueTO>,
    #[schema(value_type = String, format = "date-time")]
    pub created_at: time::PrimitiveDateTime,
    pub created_by: Arc<str>,
    #[schema(value_type = Option<String>, format = "date-time")]
    pub deleted_at: Option<time::PrimitiveDateTime>,
    pub deleted_by: Option<Arc<str>>,
}

#[cfg(feature = "service-impl")]
impl From<&service::billing_period::BillingPeriodSalesPerson> for BillingPeriodSalesPersonTO {
    fn from(sp: &service::billing_period::BillingPeriodSalesPerson) -> Self {
        let values = sp
            .values
            .iter()
            .map(|(k, v)| (k.as_str().to_string(), BillingPeriodValueTO::from(v)))
            .collect();

        Self {
            id: sp.id,
            sales_person_id: sp.sales_person_id,
            values,
            created_at: sp.created_at,
            created_by: sp.created_by.clone(),
            deleted_at: sp.deleted_at,
            deleted_by: sp.deleted_by.clone(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct BillingPeriodTO {
    pub id: Uuid,
    pub start_date: time::Date,
    pub end_date: time::Date,
    pub snapshot_schema_version: u32,
    pub sales_persons: Arc<[BillingPeriodSalesPersonTO]>,
    #[schema(value_type = String, format = "date-time")]
    pub created_at: time::PrimitiveDateTime,
    pub created_by: Arc<str>,
    #[schema(value_type = Option<String>, format = "date-time")]
    pub deleted_at: Option<time::PrimitiveDateTime>,
    pub deleted_by: Option<Arc<str>>,
}

#[cfg(feature = "service-impl")]
impl From<&service::billing_period::BillingPeriod> for BillingPeriodTO {
    fn from(bp: &service::billing_period::BillingPeriod) -> Self {
        Self {
            id: bp.id,
            start_date: bp.start_date.to_date(),
            end_date: bp.end_date.to_date(),
            snapshot_schema_version: bp.snapshot_schema_version,
            sales_persons: bp
                .sales_persons
                .iter()
                .map(BillingPeriodSalesPersonTO::from)
                .collect(),
            created_at: bp.created_at,
            created_by: bp.created_by.clone(),
            deleted_at: bp.deleted_at,
            deleted_by: bp.deleted_by.clone(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CreateBillingPeriodRequestTO {
    pub end_date: time::Date,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, ToSchema)]
pub enum TemplateEngineTO {
    #[serde(rename = "tera")]
    #[default]
    Tera,
    #[serde(rename = "minijinja")]
    MiniJinja,
}

#[cfg(feature = "service-impl")]
impl From<&service::text_template::TemplateEngine> for TemplateEngineTO {
    fn from(engine: &service::text_template::TemplateEngine) -> Self {
        match engine {
            service::text_template::TemplateEngine::Tera => Self::Tera,
            service::text_template::TemplateEngine::MiniJinja => Self::MiniJinja,
        }
    }
}

#[cfg(feature = "service-impl")]
impl From<&TemplateEngineTO> for service::text_template::TemplateEngine {
    fn from(engine: &TemplateEngineTO) -> Self {
        match engine {
            TemplateEngineTO::Tera => Self::Tera,
            TemplateEngineTO::MiniJinja => Self::MiniJinja,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, ToSchema)]
pub struct TextTemplateTO {
    #[serde(default)]
    pub id: Uuid,
    #[serde(default)]
    pub name: Option<Arc<str>>,
    pub template_type: Arc<str>,
    pub template_text: Arc<str>,
    #[serde(default)]
    pub template_engine: TemplateEngineTO,
    #[serde(default)]
    pub created_at: Option<time::PrimitiveDateTime>,
    #[serde(default)]
    pub created_by: Option<Arc<str>>,
    #[serde(default)]
    pub deleted: Option<time::PrimitiveDateTime>,
    #[serde(default)]
    pub deleted_by: Option<Arc<str>>,
    #[serde(rename = "$version")]
    #[serde(default)]
    pub version: Uuid,
}

#[cfg(feature = "service-impl")]
impl From<&service::text_template::TextTemplate> for TextTemplateTO {
    fn from(text_template: &service::text_template::TextTemplate) -> Self {
        Self {
            id: text_template.id,
            name: text_template.name.clone(),
            template_type: text_template.template_type.clone(),
            template_text: text_template.template_text.clone(),
            template_engine: TemplateEngineTO::from(&text_template.template_engine),
            created_at: text_template.created_at,
            created_by: text_template.created_by.clone(),
            deleted: text_template.deleted,
            deleted_by: text_template.deleted_by.clone(),
            version: text_template.version,
        }
    }
}

#[cfg(feature = "service-impl")]
impl From<&TextTemplateTO> for service::text_template::TextTemplate {
    fn from(text_template: &TextTemplateTO) -> Self {
        Self {
            id: text_template.id,
            name: text_template.name.clone(),
            template_type: text_template.template_type.clone(),
            template_text: text_template.template_text.clone(),
            template_engine: service::text_template::TemplateEngine::from(&text_template.template_engine),
            created_at: text_template.created_at,
            created_by: text_template.created_by.clone(),
            deleted: text_template.deleted,
            deleted_by: text_template.deleted_by.clone(),
            version: text_template.version,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, ToSchema)]
pub struct CreateTextTemplateRequestTO {
    pub name: Option<Arc<str>>,
    pub template_type: Arc<str>,
    pub template_text: Arc<str>,
    #[serde(default)]
    pub template_engine: TemplateEngineTO,
}

#[derive(Serialize, Deserialize, Clone, Debug, ToSchema)]
pub struct UpdateTextTemplateRequestTO {
    pub name: Option<Arc<str>>,
    pub template_type: Arc<str>,
    pub template_text: Arc<str>,
    #[serde(default)]
    pub template_engine: TemplateEngineTO,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct BlockTO {
    pub year: u32,
    pub week: u8,
    pub sales_person: Option<SalesPersonTO>,
    pub day_of_week: DayOfWeekTO,
    #[schema(value_type = String, format = "time")]
    pub from: time::Time,
    #[schema(value_type = String, format = "time")]
    pub to: time::Time,
    pub bookings: Vec<BookingTO>,
    pub slots: Vec<SlotTO>,
}

#[cfg(feature = "service-impl")]
impl From<&service::block::Block> for BlockTO {
    fn from(block: &service::block::Block) -> Self {
        Self {
            year: block.year,
            week: block.week,
            sales_person: block
                .sales_person
                .as_ref()
                .map(|sp| SalesPersonTO::from(sp.as_ref())),
            day_of_week: block.day_of_week.into(),
            from: block.from,
            to: block.to,
            bookings: block.bookings.iter().map(BookingTO::from).collect(),
            slots: block.slots.iter().map(SlotTO::from).collect(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, ToSchema)]
pub struct ShiftplanAssignmentTO {
    pub shiftplan_id: Uuid,
    #[serde(default = "default_permission_level")]
    pub permission_level: String,
}

fn default_permission_level() -> String {
    "available".to_string()
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct ToggleTO {
    pub name: Arc<str>,
    pub enabled: bool,
    #[serde(default)]
    pub description: Option<Arc<str>>,
    #[serde(default)]
    pub value: Option<Arc<str>>,
}

#[cfg(feature = "service-impl")]
impl From<&service::toggle::Toggle> for ToggleTO {
    fn from(toggle: &service::toggle::Toggle) -> Self {
        Self {
            name: toggle.name.clone(),
            enabled: toggle.enabled,
            description: toggle.description.clone(),
            value: toggle.value.clone(),
        }
    }
}

#[cfg(feature = "service-impl")]
impl From<&ToggleTO> for service::toggle::Toggle {
    fn from(toggle: &ToggleTO) -> Self {
        Self {
            name: toggle.name.clone(),
            enabled: toggle.enabled,
            description: toggle.description.clone(),
            value: toggle.value.clone(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct ToggleGroupTO {
    pub name: Arc<str>,
    #[serde(default)]
    pub description: Option<Arc<str>>,
}

#[cfg(feature = "service-impl")]
impl From<&service::toggle::ToggleGroup> for ToggleGroupTO {
    fn from(group: &service::toggle::ToggleGroup) -> Self {
        Self {
            name: group.name.clone(),
            description: group.description.clone(),
        }
    }
}

#[cfg(feature = "service-impl")]
impl From<&ToggleGroupTO> for service::toggle::ToggleGroup {
    fn from(group: &ToggleGroupTO) -> Self {
        Self {
            name: group.name.clone(),
            description: group.description.clone(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, ToSchema)]
pub struct ImpersonateTO {
    pub impersonating: bool,
    #[serde(default)]
    pub user_id: Option<Arc<str>>,
}

// ─────────────────────────────────────────────────────────────────────────
// AbsencePeriod (Phase 1 — Range-based absence domain)
// ─────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
pub enum AbsenceCategoryTO {
    Vacation,
    SickLeave,
    UnpaidLeave,
}

#[cfg(feature = "service-impl")]
impl From<&service::absence::AbsenceCategory> for AbsenceCategoryTO {
    fn from(c: &service::absence::AbsenceCategory) -> Self {
        match c {
            service::absence::AbsenceCategory::Vacation => Self::Vacation,
            service::absence::AbsenceCategory::SickLeave => Self::SickLeave,
            service::absence::AbsenceCategory::UnpaidLeave => Self::UnpaidLeave,
        }
    }
}
#[cfg(feature = "service-impl")]
impl From<&AbsenceCategoryTO> for service::absence::AbsenceCategory {
    fn from(c: &AbsenceCategoryTO) -> Self {
        match c {
            AbsenceCategoryTO::Vacation => Self::Vacation,
            AbsenceCategoryTO::SickLeave => Self::SickLeave,
            AbsenceCategoryTO::UnpaidLeave => Self::UnpaidLeave,
        }
    }
}

/// Tageshälfte einer Absence-Periode (Phase 8.3, D-02 zweiwertig).
/// Wire-Default `Full` für Backwards-Compat mit Clients, die das Feld
/// noch nicht setzen (CONTEXT.md "No-Drift-Garantie für Bestandsdaten").
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, ToSchema, Default)]
pub enum DayFractionTO {
    #[default]
    Full,
    Half,
}

#[cfg(feature = "service-impl")]
impl From<&service::absence::DayFraction> for DayFractionTO {
    fn from(f: &service::absence::DayFraction) -> Self {
        match f {
            service::absence::DayFraction::Full => Self::Full,
            service::absence::DayFraction::Half => Self::Half,
        }
    }
}

#[cfg(feature = "service-impl")]
impl From<&DayFractionTO> for service::absence::DayFraction {
    fn from(f: &DayFractionTO) -> Self {
        match f {
            DayFractionTO::Full => Self::Full,
            DayFractionTO::Half => Self::Half,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct AbsencePeriodTO {
    #[serde(default)]
    pub id: Uuid,
    pub sales_person_id: Uuid,
    pub category: AbsenceCategoryTO,
    #[schema(value_type = String, format = "date")]
    pub from_date: time::Date,
    #[schema(value_type = String, format = "date")]
    pub to_date: time::Date,
    #[serde(default)]
    pub description: Arc<str>,
    #[serde(default)]
    pub created: Option<time::PrimitiveDateTime>,
    #[serde(default)]
    pub deleted: Option<time::PrimitiveDateTime>,
    #[serde(rename = "$version")]
    #[serde(default)]
    pub version: Uuid,
    #[serde(default)]
    pub day_fraction: DayFractionTO,
    /// Read-only Anzeige-Feld: die abgeleiteten Urlaubs-/Abwesenheitstage dieser
    /// Periode = Anzahl der AKTIVEN Arbeitstage im Range (ohne Feiertage) ×
    /// Day-Fraction (0.5 bei `Half`). Vom List-Endpoint befüllt — Single Source
    /// of Truth ist `AbsenceService::derive_hours_for_range`. Auf Create/Update-
    /// Responses und Wire-Roundtrips Default 0.0 (nicht persistiert).
    #[serde(default)]
    pub derived_days: f32,
}

#[cfg(feature = "service-impl")]
impl From<&service::absence::AbsencePeriod> for AbsencePeriodTO {
    fn from(a: &service::absence::AbsencePeriod) -> Self {
        Self {
            id: a.id,
            sales_person_id: a.sales_person_id,
            category: (&a.category).into(),
            from_date: a.from_date,
            to_date: a.to_date,
            description: a.description.clone(),
            created: a.created,
            deleted: a.deleted,
            version: a.version,
            day_fraction: (&a.day_fraction).into(),
            // Default; vom List-Endpoint via derive_hours_for_range überschrieben.
            derived_days: 0.0,
        }
    }
}
#[cfg(feature = "service-impl")]
impl From<&AbsencePeriodTO> for service::absence::AbsencePeriod {
    fn from(a: &AbsencePeriodTO) -> Self {
        Self {
            id: a.id,
            sales_person_id: a.sales_person_id,
            category: (&a.category).into(),
            from_date: a.from_date,
            to_date: a.to_date,
            description: a.description.clone(),
            created: a.created,
            deleted: a.deleted,
            version: a.version,
            day_fraction: (&a.day_fraction).into(),
        }
    }
}

// ──────────────────────────────────────────────────────────────────────
// Phase 8.5 (Plan 03) — Convert-Endpoint + Read-Projektion DTOs
// ──────────────────────────────────────────────────────────────────────
//
// Drei neue DTOs:
// * `ConvertExtraHoursRequestTO` — Body für POST /extra-hours/{id}/convert-to-absence
// * `ExtraHoursMarkerTO`          — Plan 04 Read-Projektion: lebende extra_hours mit Inline-Daten
// * `AbsenceListWithProjectionTO` — Plan 04 Read-Projektion: absence_periods + hourly_markers
//
// KEIN `#[cfg(feature = "service-impl")]`-Mapping: Diese TOs werden im REST-Handler
// direkt gemappt. Das hält den WASM-Build des Frontends sauber (kein service-Crate Pull-in).

/// Request-Body für `POST /extra-hours/{id}/convert-to-absence`.
/// HR konvertiert eine einzelne extra_hours-Row (Vacation/SickLeave/UnpaidLeave)
/// in eine absence_period mit HR-definiertem Datumsbereich.
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct ConvertExtraHoursRequestTO {
    #[schema(value_type = String, format = "date")]
    pub start: time::Date,
    #[schema(value_type = String, format = "date")]
    pub end: time::Date,
    #[serde(default)]
    pub day_fraction: Option<DayFractionTO>,
}

/// Plan 04 Read-Projektion: Repräsentiert eine lebende (nicht soft-deletete)
/// `extra_hours`-Row als leichtgewichtigen Marker für die HR-Übersicht.
/// Enthält alle für die Inline-Konvertierung benötigten Felder.
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct ExtraHoursMarkerTO {
    pub extra_hours_id: Uuid,
    pub sales_person_id: Uuid,
    #[schema(value_type = String, format = "date")]
    pub when: time::Date,
    pub amount: f32,
    pub category: ExtraHoursCategoryTO,
    #[serde(default)]
    pub description: Arc<str>,
    #[serde(default)]
    pub person_name: Arc<str>,
    /// Read-only Anzeige-Feld: die aus `amount` (Stunden) abgeleiteten
    /// Anzeige-Tage am `when`-Datum = `amount / hours_per_day` des dort aktiven
    /// Arbeitsvertrags (`expected_hours / workdays_per_week`). Vom List-Endpoint
    /// befüllt — Single Source of Truth ist
    /// `AbsenceService::derive_days_for_hourly_markers`. Kein aktiver Vertrag /
    /// `hours_per_day <= 0` ⇒ 0.0. Auf Wire-Roundtrips Default 0.0.
    #[serde(default)]
    pub derived_days: f32,
    /// Read-only Vorschlag-Feld (UV-01): das arbeitstag-basierte Enddatum des
    /// Convert-Bereichs. Der Bereich `[when, suggested_end]` enthält exakt
    /// `derived_days` aktive Arbeitstage (Wochenenden, Feiertage und
    /// Wochen-Deckelung berücksichtigt). Bei is_full_week = true ist
    /// `suggested_end` der Sonntag der ISO-Woche von `when` (Mo–So). Fallback:
    /// `suggested_end == when`. Vom List-Endpoint befüllt via
    /// `AbsenceService::suggest_convert_ranges_for_markers`. Nie `#[serde(default)]`
    /// — wird immer vom Producer gesetzt (analog zu `when`).
    #[schema(value_type = String, format = "date")]
    pub suggested_end: time::Date,
    /// Read-only Flag (UV-02): `true` iff `amount` exakt der Wochen-Soll-Stunden
    /// (`expected_hours`) des am `when` aktiven Vertrags entspricht (f32-Epsilon).
    /// Dient dem Frontend als Hinweis, ob der Marker eine volle Woche darstellt —
    /// in diesem Fall schlägt das Backend Mo–So der Kalenderwoche als Range vor.
    /// Default `false` (kein aktiver Vertrag oder keine genaue Übereinstimmung).
    #[serde(default)]
    pub is_full_week: bool,
}

/// Plan 04 Read-Projektion: Kombinierte HR-Übersicht mit absence_periods
/// und noch nicht konvertierten `extra_hours`-Markern nebeneinander.
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct AbsenceListWithProjectionTO {
    pub absence_periods: Vec<AbsencePeriodTO>,
    pub hourly_markers: Vec<ExtraHoursMarkerTO>,
}

// ──────────────────────────────────────────────────────────────────────
// Phase 3 — Cross-Source-Warning + Wrapper-Result-DTOs
// ──────────────────────────────────────────────────────────────────────
//
// 5 inline DTOs für die Phase-3 REST-Surface:
// * `WarningTO`             — Tag-Enum (5 Varianten), JSON-Form
//                             `{ "kind": ..., "data": { ... } }`.
// * `UnavailabilityMarkerTO`— Tag-Enum (3 Varianten) für die per-sales-
//                             person-Sicht (`ShiftplanDayTO.unavailable`).
// * `BookingCreateResultTO` — Wrapper für `POST /shiftplan-edit/booking`.
// * `CopyWeekResultTO`      — Wrapper für `POST /shiftplan-edit/copy-week`.
// * `AbsencePeriodCreateResultTO` — Wrapper für `POST /absence-period`
//                             und `PATCH /absence-period/{id}`.
//
// Tag-Enums nutzen `#[serde(tag = "kind", content = "data",
// rename_all = "snake_case")]` (utoipa-5-Support für `#[serde(tag,
// content)]`, RESEARCH.md Pattern 4).

/// Cross-Source-Konflikt-Warning für REST. Eine Warning pro betroffenem
/// Booking-Tag (D-Phase3-15: KEINE De-Dup zwischen Quellen).
///
/// JSON-Form: `{ "kind": "booking_on_absence_day", "data": { ... } }`.
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
#[serde(tag = "kind", content = "data", rename_all = "snake_case")]
pub enum WarningTO {
    /// Beim Anlegen eines Bookings auf einem Tag, der durch eine
    /// AbsencePeriod abgedeckt ist (Reverse-Warning, BOOK-02).
    BookingOnAbsenceDay {
        booking_id: Uuid,
        #[schema(value_type = String, format = "date")]
        date: time::Date,
        absence_id: Uuid,
        category: AbsenceCategoryTO,
    },
    /// Beim Anlegen eines Bookings auf einem Tag, der durch
    /// `sales_person_unavailable` abgedeckt ist (Reverse-Warning,
    /// BOOK-02).
    BookingOnUnavailableDay {
        booking_id: Uuid,
        year: u32,
        week: u8,
        day_of_week: DayOfWeekTO,
    },
    /// Beim Anlegen einer AbsencePeriod, die ein bestehendes Booking
    /// überlappt (Forward-Warning, BOOK-01).
    AbsenceOverlapsBooking {
        absence_id: Uuid,
        booking_id: Uuid,
        #[schema(value_type = String, format = "date")]
        date: time::Date,
    },
    /// Beim Anlegen einer AbsencePeriod, die einen bestehenden manuellen
    /// `sales_person_unavailable`-Eintrag überdeckt (Forward-Warning,
    /// BOOK-01, D-Phase3-16: KEIN Auto-Cleanup).
    AbsenceOverlapsManualUnavailable {
        absence_id: Uuid,
        unavailable_id: Uuid,
    },
    /// Phase 5 (D-08): Wire-Mirror von `service::warning::Warning::PaidEmployeeLimitExceeded`.
    /// Emittiert wenn der Live-Count an bezahlten Mitarbeiter:innen in
    /// (year, week, slot) das konfigurierte `max_paid_employees`-Limit
    /// strikt übersteigt (`current > max`, D-06). Buchung wird trotzdem
    /// persistiert (D-07). JSON-Tag (auto via `rename_all = "snake_case"`):
    /// `paid_employee_limit_exceeded`.
    PaidEmployeeLimitExceeded {
        slot_id: Uuid,
        booking_id: Uuid,
        year: u32,
        week: u8,
        current_paid_count: u8,
        max_paid_employees: u8,
    },
}

#[cfg(feature = "service-impl")]
impl From<&service::warning::Warning> for WarningTO {
    fn from(w: &service::warning::Warning) -> Self {
        match w {
            service::warning::Warning::BookingOnAbsenceDay {
                booking_id,
                date,
                absence_id,
                category,
            } => Self::BookingOnAbsenceDay {
                booking_id: *booking_id,
                date: *date,
                absence_id: *absence_id,
                category: category.into(),
            },
            service::warning::Warning::BookingOnUnavailableDay {
                booking_id,
                year,
                week,
                day_of_week,
            } => Self::BookingOnUnavailableDay {
                booking_id: *booking_id,
                year: *year,
                week: *week,
                day_of_week: (*day_of_week).into(),
            },
            service::warning::Warning::AbsenceOverlapsBooking {
                absence_id,
                booking_id,
                date,
            } => Self::AbsenceOverlapsBooking {
                absence_id: *absence_id,
                booking_id: *booking_id,
                date: *date,
            },
            service::warning::Warning::AbsenceOverlapsManualUnavailable {
                absence_id,
                unavailable_id,
            } => Self::AbsenceOverlapsManualUnavailable {
                absence_id: *absence_id,
                unavailable_id: *unavailable_id,
            },
            service::warning::Warning::PaidEmployeeLimitExceeded {
                slot_id,
                booking_id,
                year,
                week,
                current_paid_count,
                max_paid_employees,
            } => Self::PaidEmployeeLimitExceeded {
                slot_id: *slot_id,
                booking_id: *booking_id,
                year: *year,
                week: *week,
                current_paid_count: *current_paid_count,
                max_paid_employees: *max_paid_employees,
            },
        }
    }
}

/// Per-Tag-Marker für die per-sales-person-Sicht (D-Phase3-10). Tag-Enum
/// analog [`WarningTO`].
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
#[serde(tag = "kind", content = "data", rename_all = "snake_case")]
pub enum UnavailabilityMarkerTO {
    AbsencePeriod {
        absence_id: Uuid,
        category: AbsenceCategoryTO,
    },
    ManualUnavailable,
    /// Doppel-Quelle: AbsencePeriod UND ManualUnavailable am selben Tag.
    /// `absence_id`/`category` der AbsencePeriod werden mitgeführt
    /// (semantisch reicher).
    Both {
        absence_id: Uuid,
        category: AbsenceCategoryTO,
    },
}

#[cfg(feature = "service-impl")]
impl From<&service::shiftplan::UnavailabilityMarker> for UnavailabilityMarkerTO {
    fn from(m: &service::shiftplan::UnavailabilityMarker) -> Self {
        match m {
            service::shiftplan::UnavailabilityMarker::AbsencePeriod {
                absence_id,
                category,
            } => Self::AbsencePeriod {
                absence_id: *absence_id,
                category: category.into(),
            },
            service::shiftplan::UnavailabilityMarker::ManualUnavailable => Self::ManualUnavailable,
            service::shiftplan::UnavailabilityMarker::Both {
                absence_id,
                category,
            } => Self::Both {
                absence_id: *absence_id,
                category: category.into(),
            },
        }
    }
}

/// Wrapper für `POST /shiftplan-edit/booking` (BOOK-02 Reverse-Warning).
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct BookingCreateResultTO {
    pub booking: BookingTO,
    pub warnings: Vec<WarningTO>,
}

#[cfg(feature = "service-impl")]
impl From<&service::shiftplan_edit::BookingCreateResult> for BookingCreateResultTO {
    fn from(r: &service::shiftplan_edit::BookingCreateResult) -> Self {
        Self {
            booking: BookingTO::from(&r.booking),
            warnings: r.warnings.iter().map(WarningTO::from).collect(),
        }
    }
}

/// Wrapper für `POST /shiftplan-edit/copy-week` (BOOK-02 / D-Phase3-02).
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct CopyWeekResultTO {
    pub copied_bookings: Vec<BookingTO>,
    pub warnings: Vec<WarningTO>,
}

#[cfg(feature = "service-impl")]
impl From<&service::shiftplan_edit::CopyWeekResult> for CopyWeekResultTO {
    fn from(r: &service::shiftplan_edit::CopyWeekResult) -> Self {
        Self {
            copied_bookings: r.copied_bookings.iter().map(BookingTO::from).collect(),
            warnings: r.warnings.iter().map(WarningTO::from).collect(),
        }
    }
}

/// Wrapper für `POST /absence-period` und `PATCH /absence-period/{id}`
/// (BOOK-01 Forward-Warning).
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct AbsencePeriodCreateResultTO {
    pub absence: AbsencePeriodTO,
    pub warnings: Vec<WarningTO>,
}

#[cfg(feature = "service-impl")]
impl From<&service::absence::AbsencePeriodCreateResult> for AbsencePeriodCreateResultTO {
    fn from(r: &service::absence::AbsencePeriodCreateResult) -> Self {
        Self {
            absence: AbsencePeriodTO::from(&r.absence),
            warnings: r.warnings.iter().map(WarningTO::from).collect(),
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────
// Phase 8 — Vacation-Balance DTO (Plan 08-01 Foundation)
//
// Read-only Aggregat für UI-SPEC `VacationEntitlementCard` und
// `VacationPerPersonList` (D-03 in `08-CONTEXT.md`). Kein `$version`-
// Field (kein Optimistic-Lock — Aggregat wird stets neu berechnet).
// `From`-Impls sind hinter `feature = "service-impl"` gegated, damit der
// WASM-/Frontend-Build (`rest-types` mit `default-features = false`) den
// `service`-Crate nicht ziehen muss (Pitfall 1 in `08-RESEARCH.md`).
// ─────────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema, PartialEq)]
pub struct VacationBalanceTO {
    pub sales_person_id: Uuid,
    pub year: u32,
    /// Effektiver Anspruch (`round(base) + offset`) — IMMER gesetzt, für HR
    /// und self-only identisch (Phase 28, D-28-03).
    pub entitled_days: f32,
    pub carryover_days: i32,
    pub used_days: f32,
    pub planned_days: f32,
    pub remaining_days: f32,
    /// HR-only Breakdown (Phase 28, D-28-03): angewendeter signierter Offset.
    /// `Some(n)` nur für HR-Aufrufer, `None` für self-only (Server-seitiges
    /// API-Hiding). `Option`, damit der WASM-/Frontend-Build round-trippt.
    #[serde(default)]
    pub offset_days: Option<i32>,
    /// HR-only Breakdown (Phase 28, D-28-03): Vertragsanspruch VOR Offset
    /// (`round(base)`). `Some(..)` nur für HR-Aufrufer, sonst `None`.
    #[serde(default)]
    pub computed_entitled_days: Option<f32>,
}

#[cfg(feature = "service-impl")]
impl From<&service::vacation_balance::VacationBalance> for VacationBalanceTO {
    fn from(v: &service::vacation_balance::VacationBalance) -> Self {
        Self {
            sales_person_id: v.sales_person_id,
            year: v.year,
            entitled_days: v.entitled_days,
            carryover_days: v.carryover_days,
            used_days: v.used_days,
            planned_days: v.planned_days,
            remaining_days: v.remaining_days,
            offset_days: v.offset_days,
            computed_entitled_days: v.computed_entitled_days,
        }
    }
}

#[cfg(feature = "service-impl")]
impl From<&VacationBalanceTO> for service::vacation_balance::VacationBalance {
    fn from(v: &VacationBalanceTO) -> Self {
        Self {
            sales_person_id: v.sales_person_id,
            year: v.year,
            entitled_days: v.entitled_days,
            carryover_days: v.carryover_days,
            used_days: v.used_days,
            planned_days: v.planned_days,
            remaining_days: v.remaining_days,
            offset_days: v.offset_days,
            computed_entitled_days: v.computed_entitled_days,
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────
// Phase 28 — Vacation-Entitlement-Offset DTO (VAC-OFFSET-01, D-28-06b)
//
// Plain DTO für den HR-gated REST-CRUD-Endpoint (`POST` upsert /
// `DELETE /{sales_person_id}/{year}`). Trägt nur Primitive — kein
// `service-impl`-Gate nötig, da der Handler den Basic-Offset-Service direkt
// mit Primitiven aufruft. Year-scoped (eine aktive Zeile pro Person+Jahr,
// D-28-09).
// ─────────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema, PartialEq)]
pub struct VacationEntitlementOffsetTO {
    pub sales_person_id: Uuid,
    pub year: u32,
    /// Signierte Korrektur in ganzen Tagen (kann negativ sein).
    pub offset_days: i32,
}

// ─────────────────────────────────────────────────────────────────────────
// Phase 48 — PDF-Export-Config DTO (EXP-02/EXP-03, D-48-REST)
//
// Trägt die admin-gated PDF-Export-Konfiguration für `GET /pdf-export-config`
// und `PUT /pdf-export-config`. Sicherheitseigenschaft (T-48-02): die
// `From<&PdfExportConfig>`-Conversion setzt `webdav_app_token` IMMER auf
// `None` — der Token verlässt niemals die HTTP-Response. Im PUT-Body ist
// `webdav_app_token = None` das Signal „bestehenden Wert behalten"; ein
// gesetzter Wert überschreibt.
// ─────────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
pub struct PdfExportConfigTO {
    pub enabled: bool,
    pub nextcloud_url: Option<Arc<str>>,
    pub webdav_user: Option<Arc<str>>,
    /// Admin-Token für den WebDAV-Zugriff. IMMER maskiert (`None`) in
    /// Response-Bodies — der Server sendet den Token NICHT zurück. Im PUT-
    /// Request bedeutet `None` „Token unverändert lassen", `Some(v)` „neuen
    /// Token setzen".
    pub webdav_app_token: Option<Arc<str>>,
    pub target_folder: Option<Arc<str>>,
    pub weeks_horizon: u32,
    pub cron_schedule: Arc<str>,
    pub last_success_at: Option<PrimitiveDateTime>,
    pub last_error_at: Option<PrimitiveDateTime>,
    pub last_error_message: Option<Arc<str>>,
}

#[cfg(feature = "service-impl")]
impl From<&service::pdf_export_config::PdfExportConfig> for PdfExportConfigTO {
    fn from(cfg: &service::pdf_export_config::PdfExportConfig) -> Self {
        // Sicherheits-Kritischer Punkt (T-48-02): Token wird IMMER auf None
        // gesetzt — auch für Admin-Rollen. Die UI zeigt ein leeres Feld mit
        // Placeholder, und ein leeres Feld beim PUT bedeutet „unverändert".
        Self {
            enabled: cfg.enabled,
            nextcloud_url: cfg.nextcloud_url.clone(),
            webdav_user: cfg.webdav_user.clone(),
            webdav_app_token: None,
            target_folder: cfg.target_folder.clone(),
            weeks_horizon: cfg.weeks_horizon,
            cron_schedule: cfg.cron_schedule.clone(),
            last_success_at: cfg.last_success_at,
            last_error_at: cfg.last_error_at,
            last_error_message: cfg.last_error_message.clone(),
        }
    }
}

// =====================
// User Invitation API (migrated from rest/src/user_invitation.rs in v1.2 Phase 6)
// =====================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum InvitationStatus {
    /// Invitation is valid and can be used
    Valid,
    /// Invitation has expired and cannot be used
    Expired,
    /// Invitation has already been redeemed
    Redeemed,
    /// Invitation session has been revoked
    #[serde(rename = "sessionrevoked")]
    SessionRevoked,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct GenerateInvitationRequest {
    /// Username of the user to invite
    pub username: String,
    /// Expiration time in hours (default: 168 hours = 7 days)
    pub expiration_hours: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ToSchema)]
pub struct InvitationResponse {
    /// Unique ID of the invitation
    pub id: Uuid,
    /// Username of the invited user
    pub username: String,
    /// Invitation token (UUID)
    pub token: Uuid,
    /// Complete invitation link URL
    pub invitation_link: String,
    /// When the invitation was redeemed (null if not yet redeemed; RFC3339 string for WASM-compat)
    pub redeemed_at: Option<String>,
    /// Current status of the invitation
    pub status: InvitationStatus,
}

#[cfg(feature = "service-impl")]
impl From<service::user_invitation::InvitationStatus> for InvitationStatus {
    fn from(status: service::user_invitation::InvitationStatus) -> Self {
        match status {
            service::user_invitation::InvitationStatus::Valid => Self::Valid,
            service::user_invitation::InvitationStatus::Expired => Self::Expired,
            service::user_invitation::InvitationStatus::Redeemed => Self::Redeemed,
            service::user_invitation::InvitationStatus::SessionRevoked => Self::SessionRevoked,
        }
    }
}

/// Body shape for the HTTP-403 returned when a deprecated ExtraHoursCategory
/// is POST'd after the cutover flag is on (D-Phase4-09).
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct ExtraHoursCategoryDeprecatedErrorTO {
    /// Always `"extra_hours_category_deprecated"`.
    pub error: String,
    /// Lowercase variant name (e.g. `"vacation"`).
    pub category: String,
    /// User-facing migration hint.
    pub message: String,
}

// ─────────────────────────────────────────────────────────────────────────
// Phase 8 Plan 08-07 Gap-Closure (Task 2) — Feature-Flag REST-DTO
//
// Read-only DTO für `GET /feature-flag/{key}` (auth-only). Liefert den
// aktuellen Wert eines Feature-Flags zurück; unbekannte Keys liefern
// `enabled: false` (fail-safe, kein 404). Das Frontend nutzt das, um den
// Cutover-Zustand (`absence_range_source_active`) bei App-Start zu kennen.
//
// `From`-Impl ist hinter `feature = "service-impl"` gegated, damit der
// WASM-/Frontend-Build den `service`-Crate nicht ziehen muss (analog
// `VacationBalanceTO`).
// ─────────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
#[cfg_attr(feature = "service-impl", derive(PartialEq))]
pub struct FeatureFlagTO {
    /// Flag-Key (z.B. `"absence_range_source_active"`).
    pub key: String,
    /// Aktueller Wert des Flags. `false` bei unbekanntem Key (fail-safe).
    pub enabled: bool,
    /// Optionale Beschreibung aus der `feature_flag.description`-Spalte.
    pub description: Option<String>,
}

#[cfg(feature = "service-impl")]
impl FeatureFlagTO {
    /// Konstruktor für den fail-safe-"unbekannter Key"-Pfad. Liefert
    /// `enabled: false` und `description: None`.
    pub fn unknown(key: &str) -> Self {
        Self {
            key: key.to_string(),
            enabled: false,
            description: None,
        }
    }
}

#[cfg(feature = "service-impl")]
impl From<&service::feature_flag::FeatureFlag> for FeatureFlagTO {
    fn from(flag: &service::feature_flag::FeatureFlag) -> Self {
        Self {
            key: flag.key.as_ref().to_string(),
            enabled: flag.enabled,
            description: flag.description.as_deref().map(str::to_string),
        }
    }
}


#[cfg(test)]
mod day_fraction_dto_tests {
    //! Phase 8.3 — Halbtag-Support.
    //!
    //! Sichert die Wire-Form von `DayFractionTO`:
    //! - `Default = Full` (Backwards-Compat-Garantie für `#[serde(default)]`
    //!   auf `AbsencePeriodTO.day_fraction`).
    //! - PascalCase-Serde-Roundtrip (`"Full"` / `"Half"`) analog zum
    //!   `AbsenceCategoryTO`-Pattern.
    use super::*;

    #[test]
    fn day_fraction_to_default_is_full() {
        assert_eq!(DayFractionTO::default(), DayFractionTO::Full);
    }

    #[test]
    fn day_fraction_to_serde_roundtrip_pascalcase() {
        let json = serde_json::to_string(&DayFractionTO::Half).expect("serialize Half");
        assert_eq!(json, "\"Half\"");
        let parsed: DayFractionTO = serde_json::from_str("\"Full\"").expect("deserialize Full");
        assert_eq!(parsed, DayFractionTO::Full);
    }
}

/// CVC-01: Fraktionaler Round-Trip-Test fuer `committed_voluntary`.
///
/// Pinnt die Garantie, dass ein fraktionaler Wert (2.5) die vollstaendige
/// Konversionskette `EmployeeWorkDetails` -> `EmployeeWorkDetailsTO` ->
/// `EmployeeWorkDetails` unveraendert ueberlebt (Float-Epsilon-Vergleich).
///
/// Dieses Modul ist nur bei aktivem `service-impl`-Feature verfuegbar, da
/// die `From`-Impls zwischen Service-Struct und TO ebenfalls hinter diesem
/// Feature-Gate liegen.
#[cfg(all(test, feature = "service-impl"))]
mod test_employee_work_details_round_trip {
    use super::*;
    use service::employee_work_details::EmployeeWorkDetails;
    use shifty_utils::DayOfWeek;
    use uuid::Uuid;

    fn make_service_struct(committed_voluntary: f32) -> EmployeeWorkDetails {
        EmployeeWorkDetails {
            id: Uuid::new_v4(),
            sales_person_id: Uuid::new_v4(),
            expected_hours: 8.0,
            from_day_of_week: DayOfWeek::Monday,
            from_calendar_week: 1,
            from_year: 2026,
            to_day_of_week: DayOfWeek::Sunday,
            to_calendar_week: 52,
            to_year: 2026,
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
            vacation_days: 20,
            created: None,
            deleted: None,
            version: Uuid::new_v4(),
        }
    }

    /// CVC-01: committed_voluntary = 2.5 ueberlebt den Round-Trip
    /// EmployeeWorkDetails -> EmployeeWorkDetailsTO -> EmployeeWorkDetails
    /// unveraendert (Epsilon-Vergleich).
    #[test]
    fn committed_voluntary_fractional_survives_service_to_to_roundtrip() {
        let original = make_service_struct(2.5);

        // Forward: EmployeeWorkDetails -> EmployeeWorkDetailsTO
        let to = EmployeeWorkDetailsTO::from(&original);
        assert!(
            (to.committed_voluntary - 2.5).abs() < f32::EPSILON,
            "committed_voluntary must be 2.5 in TO (got {})",
            to.committed_voluntary
        );

        // Backward: EmployeeWorkDetailsTO -> EmployeeWorkDetails
        let roundtrip = EmployeeWorkDetails::from(&to);
        assert!(
            (roundtrip.committed_voluntary - 2.5).abs() < f32::EPSILON,
            "committed_voluntary must survive full round-trip unchanged: expected 2.5, got {}",
            roundtrip.committed_voluntary
        );
    }
}

/// CVC-07b: `WeeklySummaryTO` carries `committed_voluntary_hours` and maps it from
/// the service-layer `WeeklySummary` (Band 1, the pledge).
///
/// The From-mapping test lives behind `service-impl` (where the `From<&WeeklySummary>`
/// impl is gated). The serde-default test needs no feature flag.
#[cfg(all(test, feature = "service-impl"))]
mod test_weekly_summary_committed_voluntary {
    use super::*;
    use service::booking_information::WeeklySummary;

    fn make_weekly_summary(committed_voluntary_hours: f32) -> WeeklySummary {
        WeeklySummary {
            year: 2026,
            week: 12,
            overall_available_hours: 17.0,
            required_hours: 30.0,
            paid_hours: 10.0,
            volunteer_hours: 2.0,
            committed_voluntary_hours,
            monday_available_hours: 0.0,
            tuesday_available_hours: 0.0,
            wednesday_available_hours: 0.0,
            thursday_available_hours: 0.0,
            friday_available_hours: 0.0,
            saturday_available_hours: 0.0,
            sunday_available_hours: 0.0,
            working_hours_per_sales_person: Arc::from([]),
            sales_person_absences: Arc::from([]),
        }
    }

    /// CVC-07b: committed_voluntary_hours = 5.0 survives the
    /// WeeklySummary -> WeeklySummaryTO From-mapping unchanged.
    #[test]
    fn committed_voluntary_hours_maps_service_to_to() {
        let ws = make_weekly_summary(5.0);
        let to = WeeklySummaryTO::from(&ws);
        assert!(
            (to.committed_voluntary_hours - 5.0).abs() < f32::EPSILON,
            "committed_voluntary_hours must be 5.0 in TO (got {})",
            to.committed_voluntary_hours
        );
    }
}

/// CVC-07b (Pitfall 7): Wire-backward-compat — JSON without `committed_voluntary_hours`
/// deserializes to `WeeklySummaryTO` with the field defaulting to 0.0 (no deser error).
#[cfg(test)]
mod test_weekly_summary_to_serde_default {
    use super::*;

    #[test]
    fn committed_voluntary_hours_defaults_to_zero_when_absent() {
        let json = r#"{
            "year": 2026,
            "week": 12,
            "overall_available_hours": 12.0,
            "required_hours": 30.0,
            "paid_hours": 10.0,
            "volunteer_hours": 2.0,
            "monday_available_hours": 0.0,
            "tuesday_available_hours": 0.0,
            "wednesday_available_hours": 0.0,
            "thursday_available_hours": 0.0,
            "friday_available_hours": 0.0,
            "saturday_available_hours": 0.0,
            "sunday_available_hours": 0.0,
            "working_hours_per_sales_person": []
        }"#;

        let to: WeeklySummaryTO =
            serde_json::from_str(json).expect("legacy JSON without committed_voluntary_hours must deserialize");
        assert!(
            (to.committed_voluntary_hours - 0.0).abs() < f32::EPSILON,
            "committed_voluntary_hours must default to 0.0 when absent (got {})",
            to.committed_voluntary_hours
        );
    }
}

/// Phase 55 (HR-ALERT-01, 55-03): Wire-backward-compat — JSON eines
/// `ShortEmployeeReportTO` OHNE die neuen Alert-Felder deserialisiert zu
/// `has_pending_rebooking=false` + `pending_rebooking_id=None` (serde-default,
/// Praezedenz VAA-04). Kein service-impl noetig (reiner Wire-Test).
#[cfg(test)]
mod test_short_report_to_serde_default {
    use super::*;

    #[test]
    fn short_report_to_default_flags() {
        // Payload eines aelteren Backends: enthaelt weder has_pending_rebooking
        // noch pending_rebooking_id. Beide muessen defaulten.
        let json = r##"{
            "sales_person": {
                "id": "00000000-0000-0000-0000-000000000001",
                "name": "Alice",
                "background_color": "#fff",
                "is_paid": true,
                "inactive": false,
                "$version": "00000000-0000-0000-0000-000000000002"
            },
            "balance_hours": -2.0,
            "expected_hours": 40.0,
            "dynamic_hours": 0.0,
            "overall_hours": 38.0
        }"##;

        let to: ShortEmployeeReportTO = serde_json::from_str(json)
            .expect("legacy JSON without the alert fields must deserialize");
        assert!(
            !to.has_pending_rebooking,
            "has_pending_rebooking must default to false when absent"
        );
        assert_eq!(
            to.pending_rebooking_id, None,
            "pending_rebooking_id must default to None when absent"
        );
        // volunteer_hours defaultet weiterhin (Regressions-Guard fuer VAA-04).
        assert_eq!(to.volunteer_hours, 0.0);
    }
}

/// Phase 51 P07 (D-51-09): `ShiftplanSlotTO.effective_to` — view-layer clipped end
/// time on the WRAPPER, not on `SlotTO`. `SlotTO` stays bidirectional-raw for
/// POST/PUT `/slot` roundtrips (rest/src/slot.rs:100,124).
#[cfg(all(test, feature = "service-impl"))]
mod test_shiftplan_slot_to_effective_to {
    use super::*;
    use service::shiftplan::{ShiftplanBooking, ShiftplanSlot};
    use service::slot::Slot;
    use shifty_utils::DayOfWeek;
    use uuid::Uuid;

    fn make_slot(from_h: u8, to_h: u8) -> Slot {
        Slot {
            id: Uuid::from_u128(0x1111),
            day_of_week: DayOfWeek::Monday,
            from: time::Time::from_hms(from_h, 0, 0).unwrap(),
            to: time::Time::from_hms(to_h, 0, 0).unwrap(),
            min_resources: 1,
            max_paid_employees: None,
            valid_from: time::Date::from_calendar_date(2026, time::Month::January, 1).unwrap(),
            valid_to: None,
            deleted: None,
            version: Uuid::from_u128(0x2222),
            shiftplan_id: None,
        }
    }

    /// P07 Task 1: Mapper propagates `effective_to` from wrapper to TO.
    /// Slot 14:00-15:00 with `effective_to=14:30` (ShortDay-clipped) →
    /// TO wrapper carries 14:30, `slot.to` stays 15:00 (raw).
    #[test]
    fn mapper_populates_effective_to_from_wrapper_and_leaves_slot_to_raw() {
        let slot = make_slot(14, 15);
        let raw_to = slot.to;
        let clipped = time::Time::from_hms(14, 30, 0).unwrap();

        let wrapper = ShiftplanSlot {
            slot,
            bookings: Vec::<ShiftplanBooking>::new(),
            current_paid_count: 0,
            effective_to: clipped,
        };

        let to: ShiftplanSlotTO = (&wrapper).into();

        assert_eq!(
            to.effective_to, clipped,
            "wrapper effective_to must land on TO.effective_to",
        );
        assert_eq!(
            to.slot.to, raw_to,
            "SlotTO.to must stay raw (D-51-09 bidirectional invariant)",
        );
    }

    /// P07 D-51-09 invariant: `SlotTO.to` roundtrip through
    /// `SlotTO -> service::slot::Slot -> SlotTO` never touches
    /// `effective_to` — proof that POST/PUT `/slot` is safe.
    #[test]
    fn slot_to_roundtrip_never_touches_effective_to() {
        let slot = make_slot(14, 15);
        let clipped = time::Time::from_hms(14, 30, 0).unwrap();
        let wrapper = ShiftplanSlot {
            slot: slot.clone(),
            bookings: Vec::<ShiftplanBooking>::new(),
            current_paid_count: 0,
            effective_to: clipped,
        };
        let to: ShiftplanSlotTO = (&wrapper).into();

        // Simulate an edit-roundtrip on the raw slot: SlotTO -> Slot -> SlotTO.
        let raw_slot: Slot = (&to.slot).into();
        let roundtripped: SlotTO = (&raw_slot).into();

        assert_eq!(
            roundtripped.to, slot.to,
            "SlotTO.to must survive edit-roundtrip unchanged (raw 15:00)",
        );
        // `effective_to` lives on the wrapper only; SlotTO carries no such field.
        // This assert is compile-time: if someone ever adds `effective_to` to
        // SlotTO, this line will fail to compile → forcing a design review.
        let _: &SlotTO = &roundtripped;

        // Compile-check: an unused binding on the clipped value keeps intent
        // explicit for future readers even though it's not otherwise consumed.
        let _ = clipped;
    }
}

// ---------------------------------------------------------------------------
// Phase 62 — Personen-Verzeichnis (PADM-01, PADM-06)
//
// Zweckgebautes Listen-DTO fuer das zusammengelegte Personen-Verzeichnis.
// Weder `UserTO` noch `SalesPersonTO` werden wiederverwendet: beide tragen
// Felder, die diese Liste nicht braucht (und im Fall der Sales Person auch
// interne Audit-/Versionsfelder), und keiner der beiden kann eine Zeile
// beschreiben, die *beide* Auspraegungen vereint. Praezedenz fuer ein kleines,
// zweckgebautes DTO in dieser Datei: `SalesPersonAbsenceTO`.
//
// Getragene Entscheidungen:
// - D-62-01: die Auspraegung ist ein explizites Enum-Feld (`kind`), keine vom
//   Frontend abgeleitete Heuristik ueber leere `Option`-Felder.
// - D-62-03: Anzeigename und Benutzername sind zwei getrennte Felder; die
//   Ableitung des Anzeigenamens passiert im Backend (Fat Backend, PADM-06).
// ---------------------------------------------------------------------------

/// Auspraegung einer Zeile im Personen-Verzeichnis (D-62-01).
///
/// Dieses Enum ist die **einzige** Quelle der Auspraegung. Das Frontend darf
/// sie niemals aus der Leerheit anderer Felder (`username`, `sales_person_id`)
/// ableiten — eine solche clientseitige Heuristik waere genau die
/// Fallback-Regel, die das Fat-Backend-Prinzip dieser Phase verbietet.
///
/// Drahtform ist `snake_case`: `"linked"`, `"sales_person_only"`,
/// `"user_only"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PersonKindTO {
    /// Die Person traegt sowohl eine lebende Sales Person als auch ein
    /// Benutzerkonto.
    Linked,
    /// Die Person traegt nur eine Sales Person, noch kein Benutzerkonto.
    SalesPersonOnly,
    /// Die Person traegt nur ein Benutzerkonto, keine Sales Person.
    UserOnly,
}

/// Eine Zeile des Personen-Verzeichnisses (PADM-01, PADM-06).
///
/// Flaches Listen-DTO mit genau den neun Feldern, die die Liste rendert — kein
/// `update_version`, kein `update_process`, kein `created`, keine
/// Loesch-Zeitstempel (T-62-03: minimale Preisgabe an der
/// Backend→Browser-Grenze).
///
/// In diesem Plan bewusst **ohne** `From`-Impl: der Domain-Typ
/// `service::person_directory::PersonEntry` entsteht erst in Plan 62-03, der
/// `#[cfg(feature = "service-impl")] impl From<&PersonEntry> for PersonEntryTO`
/// in derselben Datei nachtraegt. So kann der Frontend-Plan parallel zum
/// Business-Logic-Plan starten.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct PersonEntryTO {
    /// Identitaet der Person (Phase 61: jede Sales Person und jeder Benutzer
    /// traegt genau eine `person`).
    pub person_id: Uuid,
    /// Auspraegung der Zeile — explizit, nie abgeleitet (D-62-01).
    pub kind: PersonKindTO,
    /// Anzeigename der Zeile. **Nie** `Option` und nie leer: das Backend leitet
    /// ihn ab (Verkaeufername, sonst Benutzername), das Frontend rendert ihn
    /// stumpf (PADM-06, Success Criterion 3).
    pub display_name: Arc<str>,
    /// Benutzername. Genau dann leer, wenn die Person kein Benutzerkonto
    /// traegt. Bei einem reinen Benutzerkonto ist er identisch mit
    /// `display_name` — das Frontend unterdrueckt die Dopplung nicht (D-62-03).
    pub username: Option<Arc<str>>,
    /// Genau dann gefuellt, wenn die Person eine lebende Sales Person traegt.
    pub sales_person_id: Option<Uuid>,
    /// Farbe der Sales Person. Genau dann gefuellt, wenn die Person eine
    /// lebende Sales Person traegt.
    pub background_color: Option<Arc<str>>,
    /// Bezahlt-Flag der Sales Person. Genau dann gefuellt, wenn die Person eine
    /// lebende Sales Person traegt.
    pub is_paid: Option<bool>,
    /// Inaktiv-Flag der Sales Person. Genau dann gefuellt, wenn die Person eine
    /// lebende Sales Person traegt.
    pub inactive: Option<bool>,
    /// Rollen des Benutzerkontos. Bei fehlendem Benutzerkonto leer.
    pub roles: Vec<Arc<str>>,
}

/// Phase 62 (62-03): Transport-Mapping des Personen-Verzeichnisses.
///
/// Rein feldweise — es rechnet nichts nach. Insbesondere leitet es den
/// Anzeigenamen NICHT ab: der kommt fertig aus
/// `service_impl::person_directory` (PADM-06, Success Criterion 3). Ein
/// `COALESCE` an dieser Stelle waere eine zweite Quelle derselben Wahrheit.
#[cfg(feature = "service-impl")]
impl From<&PersonKind> for PersonKindTO {
    fn from(kind: &PersonKind) -> Self {
        match kind {
            PersonKind::Linked => PersonKindTO::Linked,
            PersonKind::SalesPersonOnly => PersonKindTO::SalesPersonOnly,
            PersonKind::UserOnly => PersonKindTO::UserOnly,
        }
    }
}

#[cfg(feature = "service-impl")]
impl From<&PersonEntry> for PersonEntryTO {
    fn from(entry: &PersonEntry) -> Self {
        Self {
            person_id: entry.person_id,
            kind: PersonKindTO::from(&entry.kind),
            display_name: entry.display_name.clone(),
            username: entry.username.clone(),
            sales_person_id: entry.sales_person_id,
            background_color: entry.background_color.clone(),
            is_paid: entry.is_paid,
            inactive: entry.inactive,
            roles: entry.roles.iter().cloned().collect(),
        }
    }
}

// ---------------------------------------------------------------------------
// Phase 63 (63-04, PADM-03 / PADM-04 / PADM-05): Die Schreib-Transportformen
// der Personen-Detailansicht. Sie ergaenzen das Lese-DTO `PersonEntryTO` oben
// um die drei Eingaben, die die Detailansicht und ihr Anlege-Dialog schicken.
//
// Getragene Entscheidungen:
// - D-63-07: der Anlege-Dialog ist schlank — Anzeigename, zwei Umschalter,
//   Benutzername nur wenn der Login-Umschalter an ist.
// - PADM-06 / T-63-04-D: die Eingabe-DTOs tragen ausschliesslich Rohwerte.
//   `kind` und `display_name` einer Verzeichniszeile werden NIE vom Client
//   entgegengenommen — sie entstehen genau einmal, im Service.
// ---------------------------------------------------------------------------

/// Eingabe des Anlege-Dialogs „Eintrag anlegen" (PADM-02, D-63-07).
///
/// Der Dialog ist bewusst schlank: Farbe, Bezahlt-Kennzeichen,
/// Inaktiv-Kennzeichen und die Schichtplan-Zuordnung werden hier **nicht**
/// erfasst, sondern danach in der Detailansicht, in die der Dialog nach dem
/// Speichern weiterleitet (D-63-07).
///
/// **Die Regel „mindestens ein Umschalter muss an sein" ist eine
/// Server-Pruefung**, nicht nur eine Client-Sperre. Das Frontend deaktiviert
/// den Absende-Knopf zusaetzlich, aber der Endpoint lehnt eine Anfrage mit
/// `wants_user == false && wants_sales_person == false` unabhaengig vom
/// Client-Zustand ab (ASVS V5: die Umschalter-Sperre ist UX, nicht die
/// Sicherheitsgrenze).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct CreatePersonEntryTO {
    /// Anzeigename des neuen Eintrags. Wird bei `wants_sales_person` zum Namen
    /// der Sales Person; bei einem reinen Benutzerkonto traegt der
    /// Benutzername den Anzeigenamen (D-62-03).
    pub display_name: Arc<str>,
    /// Umschalter „Bekommt ein Login": es soll ein Benutzerkonto entstehen.
    pub wants_user: bool,
    /// Umschalter „Bekommt einen Verkaeufer-Datensatz": es soll eine Sales
    /// Person entstehen.
    pub wants_sales_person: bool,
    /// Benutzername. Genau dann gefuellt, wenn `wants_user` an ist — das Feld
    /// ist im Dialog nur sichtbar, solange der Login-Umschalter an ist.
    pub username: Option<Arc<str>>,
}

/// Antwort des Anlege-Endpoints (D-63-07).
///
/// Traegt genau ein Feld: die Identitaet des neuen Eintrags. Der Dialog
/// schliesst sich und navigiert direkt nach `/person/{person_id}/`, damit die
/// im Dialog ausgelassenen Felder dort gepflegt werden koennen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct CreatedPersonEntryTO {
    /// Identitaet der soeben angelegten Person.
    pub person_id: Uuid,
}

/// Welche Auspraegung eine Aktion betrifft (PADM-03, PADM-07).
///
/// Anders als `PersonKindTO` beschreibt dieses Enum nicht den Zustand einer
/// Zeile, sondern das **Ziel einer Aktion** — welche der beiden Seiten
/// hinzugefuegt oder entfernt werden soll.
///
/// Drahtform ist `snake_case`: `"user"`, `"sales_person"` — dieselbe
/// Konvention wie bei `PersonKindTO`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PersonFacetTO {
    /// Die Benutzerkonto-Seite der Person.
    User,
    /// Die Sales-Person-Seite der Person.
    SalesPerson,
}

/// Eingabe der beiden Auspraegungs-Aktionen „Login hinzufuegen" und
/// „Person hinzufuegen" (PADM-03).
///
/// Eine Transportform fuer beide Richtungen; welche Nutzlast gebraucht wird,
/// entscheidet `facet`:
///
/// - `facet = sales_person` → `display_name` wird gebraucht (der Name der neu
///   entstehenden Sales Person), `username` bleibt leer.
/// - `facet = user` → `username` wird gebraucht (der Name des neu entstehenden
///   Benutzerkontos), `display_name` bleibt leer.
///
/// Die jeweils unbenutzte Seite wird serverseitig ignoriert; die benoetigte
/// Seite wird serverseitig verlangt.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct AddPersonFacetTO {
    /// Welche Auspraegung hinzugefuegt werden soll.
    pub facet: PersonFacetTO,
    /// Name der neuen Sales Person. Nur bei `facet = sales_person` gefuellt.
    pub display_name: Option<Arc<str>>,
    /// Name des neuen Benutzerkontos. Nur bei `facet = user` gefuellt.
    pub username: Option<Arc<str>>,
}

/// Phase 63 (63-04): Transport-Mapping der Auspraegungs-Kennung, in beide
/// Richtungen.
///
/// Rein feldweise — es rechnet nichts nach und bewertet nichts. Die Richtung
/// `TO -> Domain` ist der Eingabe-Pfad (der Client nennt das Ziel seiner
/// Aktion), die Richtung `Domain -> TO` der Antwort-Pfad.
#[cfg(feature = "service-impl")]
impl From<&PersonFacetTO> for PersonFacet {
    fn from(facet: &PersonFacetTO) -> Self {
        match facet {
            PersonFacetTO::User => PersonFacet::User,
            PersonFacetTO::SalesPerson => PersonFacet::SalesPerson,
        }
    }
}

#[cfg(feature = "service-impl")]
impl From<&PersonFacet> for PersonFacetTO {
    fn from(facet: &PersonFacet) -> Self {
        match facet {
            PersonFacet::User => PersonFacetTO::User,
            PersonFacet::SalesPerson => PersonFacetTO::SalesPerson,
        }
    }
}

/// Phase 63 (63-04): Transport-Mapping der Anlege-Eingabe.
///
/// Rein feldweise. Insbesondere prueft es **nicht**, ob mindestens einer der
/// beiden Umschalter an ist — diese Regel gehoert in den Service, der sie
/// unabhaengig vom Client durchsetzt (ASVS V5). Eine Pruefung hier waere eine
/// zweite Quelle derselben Wahrheit.
#[cfg(feature = "service-impl")]
impl From<&CreatePersonEntryTO> for CreatePersonEntry {
    fn from(create: &CreatePersonEntryTO) -> Self {
        Self {
            display_name: create.display_name.clone(),
            wants_user: create.wants_user,
            wants_sales_person: create.wants_sales_person,
            username: create.username.clone(),
        }
    }
}

/// Phase 62 (62-02): Wire-Form des Personen-Verzeichnis-DTOs.
///
/// Fixiert die `snake_case`-Drahtform des Auspraegungs-Enums (D-62-01) und den
/// verlustfreien Serde-Roundtrip von `PersonEntryTO`. Reiner Wire-Test, kein
/// `service-impl` noetig.
#[cfg(test)]
mod test_person_directory_to_wire {
    use super::*;

    #[test]
    fn person_kind_to_serialisiert_snake_case() {
        assert_eq!(
            serde_json::to_string(&PersonKindTO::SalesPersonOnly).unwrap(),
            "\"sales_person_only\"",
        );
        assert_eq!(
            serde_json::to_string(&PersonKindTO::Linked).unwrap(),
            "\"linked\"",
        );
        assert_eq!(
            serde_json::to_string(&PersonKindTO::UserOnly).unwrap(),
            "\"user_only\"",
        );
    }

    #[test]
    fn person_entry_to_roundtrip() {
        let entry = PersonEntryTO {
            person_id: Uuid::from_u128(0x6201),
            kind: PersonKindTO::Linked,
            display_name: "Alice Example".into(),
            username: Some("alice".into()),
            sales_person_id: Some(Uuid::from_u128(0x6202)),
            background_color: Some("#ff8800".into()),
            is_paid: Some(true),
            inactive: Some(false),
            roles: vec!["hr".into(), "shiftplanner".into()],
        };

        let json = serde_json::to_string(&entry).unwrap();
        let back: PersonEntryTO = serde_json::from_str(&json).unwrap();

        assert_eq!(back, entry, "PersonEntryTO roundtrip must be lossless");
        assert!(
            json.contains("\"kind\":\"linked\""),
            "kind must ride the wire as snake_case: {json}",
        );
    }

    /// Phase 63 (63-04): die Drahtform der Auspraegungs-Kennung ist `snake_case`
    /// — dasselbe Format wie bei `PersonKindTO`, damit das Frontend nur eine
    /// Konvention kennen muss.
    #[test]
    fn person_facet_to_serialisiert_snake_case() {
        assert_eq!(
            serde_json::to_string(&PersonFacetTO::User).unwrap(),
            "\"user\"",
        );
        assert_eq!(
            serde_json::to_string(&PersonFacetTO::SalesPerson).unwrap(),
            "\"sales_person\"",
        );
    }

    /// Phase 63 (63-04): der Anlege-Dialog schickt genau vier Felder — mit und
    /// ohne Benutzername, je nach Stellung des Login-Umschalters (D-63-07).
    #[test]
    fn create_person_entry_to_roundtrip() {
        let mit_login = CreatePersonEntryTO {
            display_name: "Bea Beispiel".into(),
            wants_user: true,
            wants_sales_person: true,
            username: Some("bea".into()),
        };
        let json = serde_json::to_string(&mit_login).unwrap();
        let back: CreatePersonEntryTO = serde_json::from_str(&json).unwrap();
        assert_eq!(back, mit_login, "CreatePersonEntryTO roundtrip is lossless");

        let ohne_login = CreatePersonEntryTO {
            display_name: "Dana Ohne Login".into(),
            wants_user: false,
            wants_sales_person: true,
            username: None,
        };
        let json = serde_json::to_string(&ohne_login).unwrap();
        let back: CreatePersonEntryTO = serde_json::from_str(&json).unwrap();
        assert_eq!(
            back, ohne_login,
            "auch ohne Benutzername muss der Roundtrip verlustfrei sein",
        );
    }

    /// Phase 63 (63-04): die Antwort des Anlege-Endpoints traegt genau die
    /// Identitaet, in deren Detailansicht der Dialog weiterleitet (D-63-07).
    #[test]
    fn created_person_entry_to_roundtrip() {
        let created = CreatedPersonEntryTO {
            person_id: Uuid::from_u128(0x6304),
        };
        let json = serde_json::to_string(&created).unwrap();
        let back: CreatedPersonEntryTO = serde_json::from_str(&json).unwrap();
        assert_eq!(back, created, "CreatedPersonEntryTO roundtrip is lossless");
        assert!(
            json.contains("\"person_id\""),
            "das einzige Feld heisst person_id: {json}",
        );
    }

    /// Phase 63 (63-04): „Login hinzufuegen" und „Person hinzufuegen" teilen
    /// sich eine Transportform; jeweils genau eine der beiden Nutzlast-Seiten
    /// ist gefuellt (PADM-03).
    #[test]
    fn add_person_facet_to_roundtrip() {
        let login = AddPersonFacetTO {
            facet: PersonFacetTO::User,
            display_name: None,
            username: Some("bea".into()),
        };
        let json = serde_json::to_string(&login).unwrap();
        let back: AddPersonFacetTO = serde_json::from_str(&json).unwrap();
        assert_eq!(back, login, "AddPersonFacetTO roundtrip is lossless");
        assert!(
            json.contains("\"facet\":\"user\""),
            "facet muss als snake_case ueber die Leitung gehen: {json}",
        );

        let sales_person = AddPersonFacetTO {
            facet: PersonFacetTO::SalesPerson,
            display_name: Some("Bea Beispiel".into()),
            username: None,
        };
        let json = serde_json::to_string(&sales_person).unwrap();
        let back: AddPersonFacetTO = serde_json::from_str(&json).unwrap();
        assert_eq!(back, sales_person, "AddPersonFacetTO roundtrip is lossless");
        assert!(
            json.contains("\"facet\":\"sales_person\""),
            "facet muss als snake_case ueber die Leitung gehen: {json}",
        );
    }
}
