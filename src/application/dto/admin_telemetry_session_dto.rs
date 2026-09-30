use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct AdminTelemetrySessionDto {
    pub id: Uuid,
    pub teacher_id: Uuid,
    pub teacher_email: String,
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

#[derive(Debug, Clone, Serialize)]
pub struct AdminTelemetrySessionPageDto {
    pub items: Vec<AdminTelemetrySessionDto>,
    pub page: u32,
    pub page_size: u32,
    pub total: i64,
}
