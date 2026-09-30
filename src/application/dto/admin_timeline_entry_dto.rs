use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct AdminTimelineEntryDto {
    pub id: Uuid,
    pub telemetry_session_id: Uuid,
    pub occurred_at: DateTime<Utc>,
    pub event_type: String,
    pub application_name: String,
    pub url: Option<String>,
    pub domain: Option<String>,
    pub metadata_json: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AdminTimelineEntryPageDto {
    pub session_id: Uuid,
    pub items: Vec<AdminTimelineEntryDto>,
    pub page: u32,
    pub page_size: u32,
    pub total: i64,
}
