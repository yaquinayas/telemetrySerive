use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use crate::domain::telemetry_session::value_objects::{
    session_context::SessionContext, session_source::SessionSource,
};

#[derive(Debug, Deserialize)]
pub struct TelemetryEventItem {
    pub event_type: String,
    pub occurred_at: DateTime<Utc>,
    pub application_name: String,
    pub url: Option<String>,
    pub domain: Option<String>,
    pub metadata_json: Option<Value>,
}

#[derive(Debug, Deserialize)]
pub struct EventsBatchTelemetrySessionRequest {
    pub batch_id: Uuid,
    pub teacher_id: Uuid,
    pub events: Vec<TelemetryEventItem>,
}
