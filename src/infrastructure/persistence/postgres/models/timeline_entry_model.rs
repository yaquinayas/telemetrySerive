use chrono::{DateTime, Utc};
use uuid::Uuid;

pub struct TimelineEntryModel {
    pub id: Uuid,
    pub telemetry_session_id: Uuid,
    pub event_type: String,
    pub occurred_at: DateTime<Utc>,
    pub payload_json: serde_json::Value,
    pub created_at: DateTime<Utc>,
}