use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetrySessionDto {

    pub id: Uuid,

    pub teacher_id: Uuid,

    pub telemetry_definition_id: Uuid,

    pub telemetry_session_id: Uuid,

    pub state: String,

    pub source: String,

    pub started_at: DateTime<Utc>,

    pub ended_at: Option<DateTime<Utc>>,

    pub total_duration_seconds: i64,
}