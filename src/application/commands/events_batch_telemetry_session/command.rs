use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

#[derive(Serialize)]
pub struct TelemetryEventCommand {
    pub event_type: String,

    pub occurred_at: DateTime<Utc>,

    pub application_name: String,

    pub url: Option<String>,

    pub domain: Option<String>,

    pub metadata_json: Option<Value>,
}
pub struct EventsBatchTelemetrySessionCommand {
    pub batch_id: Uuid,
    pub session_id: Uuid,
    pub teacher_id: Uuid,
    pub events: Vec<TelemetryEventCommand>,
}
