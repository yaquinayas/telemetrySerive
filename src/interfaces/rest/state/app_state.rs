use std::sync::Arc;
use crate::{application::{
    commands::{
        complete_telemetry_session::handler::CompleteTelemetrySessionHandler,
        events_telemetry_session::handler::EventsTelemetrySessionHandler,
        events_batch_telemetry_session::handler::EventsBatchTelemetrySessionHandler,
        start_telemetry_session::handler::StartTelemetrySessionHandler,
    },
    queries::get_telemetry_session::handler::GetTelemetrySessionHandler,
    queries::get_admin_telemetry_session::handler::GetAdminTelemetrySessionHandler,
    queries::list_telemetry_sessions::handler::ListTelemetrySessionsHandler,
    queries::list_admin_timeline_entries::handler::ListAdminTimelineEntriesHandler,
}, domain::telemetry_session::{entities::telemetry_timeline_entry::TelemetryTimelineEntry, repositories::timeline_entry_repository::TimelineEntryRepository}};

#[derive(Clone)]
pub struct AppState {

    pub start_telemetry_session_handler:
        Arc<StartTelemetrySessionHandler>,

    pub events_telemetry_session_handler:
        Arc<EventsTelemetrySessionHandler>,

    pub events_batch_telemetry_session_handler:
        Arc<EventsBatchTelemetrySessionHandler>,

    pub complete_telemetry_session_handler:
        Arc<CompleteTelemetrySessionHandler>,

    pub get_telemetry_session_handler:
        Arc<GetTelemetrySessionHandler>,

    pub list_telemetry_sessions_handler:
        Arc<ListTelemetrySessionsHandler>,

    pub get_admin_telemetry_session_handler:
        Arc<GetAdminTelemetrySessionHandler>,

    pub list_admin_timeline_entries_handler:
        Arc<ListAdminTimelineEntriesHandler>,
    
    pub timeline_repositoty:
        Arc<dyn TimelineEntryRepository>,
}
