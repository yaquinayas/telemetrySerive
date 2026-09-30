use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::application::dto::admin_timeline_entry_dto::{
    AdminTimelineEntryDto, AdminTimelineEntryPageDto,
};

#[derive(Debug, Serialize)]
pub struct AdminTimelineEntryResponse {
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

impl From<AdminTimelineEntryDto> for AdminTimelineEntryResponse {
    fn from(dto: AdminTimelineEntryDto) -> Self {
        Self {
            id: dto.id,
            telemetry_session_id: dto.telemetry_session_id,
            occurred_at: dto.occurred_at,
            event_type: dto.event_type,
            application_name: dto.application_name,
            url: dto.url,
            domain: dto.domain,
            metadata_json: dto.metadata_json,
            created_at: dto.created_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct AdminTimelineEntryPageResponse {
    pub session_id: Uuid,
    pub items: Vec<AdminTimelineEntryResponse>,
    pub page: u32,
    pub page_size: u32,
    pub total: i64,
}

impl From<AdminTimelineEntryPageDto> for AdminTimelineEntryPageResponse {
    fn from(dto: AdminTimelineEntryPageDto) -> Self {
        Self {
            session_id: dto.session_id,
            items: dto.items.into_iter().map(Into::into).collect(),
            page: dto.page,
            page_size: dto.page_size,
            total: dto.total,
        }
    }
}
