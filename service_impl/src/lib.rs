use std::sync::Arc;

use async_trait::async_trait;

pub mod absence;
pub mod absence_conversion;
pub mod billing_period;
pub mod billing_period_report;
pub mod block;
pub mod block_report;
pub mod booking;
pub mod booking_information;
pub mod booking_log;
pub mod carryover;
pub mod clock;
pub mod config;
pub mod custom_extra_hours;
pub mod employee_work_details;
pub mod extra_hours;
pub mod feature_flag;
pub mod ical;
pub mod macros;
pub mod pdf_export_config;
pub mod pdf_export_scheduler;
pub mod pdf_render;
pub mod pdf_shiftplan;
pub mod permission;
pub mod person;
pub mod person_detail;
pub mod person_directory;
pub mod rebooking_batch;
pub mod rebooking_reconciliation;
pub mod reporting;
pub mod sales_person;
pub mod sales_person_shiftplan;
pub mod sales_person_unavailable;
pub mod scheduler;
pub mod session;
pub mod shiftplan;
pub mod shiftplan_catalog;
pub mod shiftplan_edit;
pub mod shiftplan_report;
pub mod shortday_gate;
pub mod slot;
pub mod special_days;
pub mod template_engine;
mod test;
pub mod text_template;
pub mod toggle;
pub mod user_invitation;
pub mod uuid_service;
pub mod vacation_balance;
pub mod vacation_entitlement_offset;
pub mod voluntary_rebooking_gate;
pub mod voluntary_rebooking_scheduler;
pub mod voluntary_stats;
pub mod webdav_client;
pub mod week_message;
pub mod week_status;

pub use permission::PermissionServiceImpl;

pub struct UserServiceImpl;

#[async_trait]
impl service::user_service::UserService for UserServiceImpl {
    type Context = Option<Arc<str>>;

    async fn current_user(
        &self,
        context: Self::Context,
    ) -> Result<Arc<str>, service::ServiceError> {
        context.ok_or_else(|| service::ServiceError::Unauthorized)
    }
}
