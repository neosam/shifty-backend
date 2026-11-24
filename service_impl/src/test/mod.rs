#[cfg(test)]
pub mod absence;
#[cfg(test)]
pub mod booking_information;
#[cfg(test)]
pub mod booking_information_vfa;
#[cfg(test)]
pub mod booking_information_vaa;
#[cfg(test)]
pub mod booking_information_chain_c;
#[cfg(test)]
pub mod booking_information_weekly_summary_year_batch;
#[cfg(test)]
pub mod booking_information_weekly_summary_year_boundary;
#[cfg(test)]
pub mod booking_information_weekly_summary_year_boundary_2026;
#[cfg(test)]
pub mod absence_conversion;
#[cfg(test)]
pub mod absence_derive_hours_range;
#[cfg(test)]
pub mod block;
#[cfg(test)]
pub mod booking;
#[cfg(test)]
pub mod booking_log;
#[cfg(test)]
pub mod carryover;
#[cfg(test)]
pub mod custom_extra_hours;
#[cfg(test)]
pub mod error_test;
#[cfg(test)]
pub mod feature_flag;
#[cfg(test)]
pub mod pdf_export_config;
#[cfg(test)]
pub mod rebooking_batch;
#[cfg(test)]
pub mod rebooking_batch_state;
#[cfg(test)]
pub mod rebooking_reconciliation;
#[cfg(test)]
pub mod rebooking_effectiveness;
#[cfg(test)]
pub mod rebooking_reference_scenario;
#[cfg(test)]
pub mod voluntary_rebooking;
#[cfg(test)]
pub mod voluntary_rebooking_scheduler;
#[cfg(test)]
pub mod rebooking_backfill;
#[cfg(test)]
pub mod pdf_export_scheduler;
#[cfg(test)]
pub mod pdf_shiftplan;
#[cfg(test)]
mod permission_test;
#[cfg(test)]
pub mod reporting_additive_merge;
#[cfg(test)]
pub mod reporting_holiday_auto_credit;
#[cfg(test)]
pub mod reporting_cap_overflow;
#[cfg(test)]
pub mod reporting_pending_rebooking;
#[cfg(test)]
pub mod reporting_no_contract_volunteer;
#[cfg(test)]
pub mod reporting_phase2_fixtures;
#[cfg(test)]
pub mod reporting_get_year;
#[cfg(test)]
pub mod reporting_year_boundary;
#[cfg(test)]
pub mod reporting_planning_target;
#[cfg(test)]
pub mod sales_person;
#[cfg(test)]
pub mod sales_person_shiftplan;
#[cfg(test)]
pub mod sales_person_unavailable;
#[cfg(test)]
pub mod shiftplan;
#[cfg(test)]
pub mod shiftplan_edit;
#[cfg(test)]
pub mod shiftplan_edit_lock;
#[cfg(test)]
pub mod shiftplan_catalog;
#[cfg(test)]
pub mod slot;
#[cfg(test)]
pub mod billing_period;
#[cfg(test)]
pub mod billing_period_report;
#[cfg(test)]
pub mod billing_period_straddling;
#[cfg(test)]
pub mod billing_period_snapshot_locking;
#[cfg(test)]
pub mod block_report;
#[cfg(test)]
pub mod session;
#[cfg(test)]
pub mod toggle;
#[cfg(test)]
pub mod employee_work_details;
#[cfg(test)]
pub mod extra_hours;
#[cfg(test)]
pub mod vacation_balance;
#[cfg(test)]
pub mod vacation_entitlement_offset;
#[cfg(test)]
pub mod voluntary_stats;
#[cfg(test)]
pub mod reporting_avg_weekly;
#[cfg(test)]
pub mod reporting_weekday_attendance;
#[cfg(test)]
pub mod reporting_attendance_gate;
#[cfg(test)]
pub mod special_days;
#[cfg(test)]
pub mod week_status;
#[cfg(test)]
pub mod shiftplan_report;
#[cfg(test)]
pub mod person_candidates;
#[cfg(test)]
pub mod person_creation;
#[cfg(test)]
pub mod person_self_gate;
#[cfg(test)]
pub mod person_merge;
#[cfg(test)]
pub mod person_detail;
#[cfg(test)]
pub mod person_detail_dao;
#[cfg(test)]
pub mod person_directory_dao;
#[cfg(test)]
pub mod person_directory;
#[cfg(test)]
pub mod template_engine;
