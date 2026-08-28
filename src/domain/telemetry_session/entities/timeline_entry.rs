use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct TimelineEntry {
    pub id: Uuid,
    pub telemetry_session_id: Uuid,
    pub event_type: String,
    pub occurred_at: DateTime<Utc>,
    pub application_name: String,
   // pub window_title: Option<String>,
    pub url: Option<String>,
    pub domain: Option<String>,
    pub metadata_json: Option<serde_json::Value>,
}

impl TimelineEntry {

    pub fn new(
        telemetry_session_id: Uuid,
        event_type: String,
        occurred_at: DateTime<Utc>,
        application_name: String,
        url: Option<String>,
       // window_title: Option<String>,
        domain: Option<String>,
        metadata_json: Option<serde_json::Value>,
    ) -> Self {

        Self {
            id: Uuid::new_v4(),
            telemetry_session_id,
            event_type,
            occurred_at,
            application_name,
          //  window_title,
            url,
            domain,
            metadata_json,
        }
    }
}
