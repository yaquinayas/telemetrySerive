use chrono::{DateTime, Utc};
use uuid::Uuid;

pub struct TelemetryTimelineEntry {
   // id: TelemetryTimelineEntryId,
   // telemetry_session_id: TelemetrySessionId,
    occurred_at: DateTime<Utc>,
    //event_type: TelemetryEventType,
    application_name: Option<String>,
    window_title: Option<String>,
    url: Option<String>,
    domain: Option<String>,
    document_name: Option<String>,
}