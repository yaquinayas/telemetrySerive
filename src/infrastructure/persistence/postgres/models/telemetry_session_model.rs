use chrono::{DateTime, Utc};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct TelemetrySessionModel {

    pub id: Uuid,

    pub teacher_id: Uuid,

    pub telemetry_definition_id: Uuid,

    pub status: String,

    pub source: String,

    pub started_at: DateTime<Utc>,

    pub ended_at: Option<DateTime<Utc>>,

    pub total_duration_seconds: i64,

    pub context_json: serde_json::Value,

    pub version: i64,

    pub created_at: DateTime<Utc>,

    pub updated_at: DateTime<Utc>,
}