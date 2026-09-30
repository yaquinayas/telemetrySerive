use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::application::dto::admin_telemetry_session_dto::{
    AdminTelemetrySessionDto, AdminTelemetrySessionPageDto,
};

#[derive(Debug, Serialize)]
pub struct AdminTelemetrySessionResponse {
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

impl From<AdminTelemetrySessionDto> for AdminTelemetrySessionResponse {
    fn from(dto: AdminTelemetrySessionDto) -> Self {
        Self {
            id: dto.id,
            teacher_id: dto.teacher_id,
            teacher_email: dto.teacher_email,
            telemetry_definition_id: dto.telemetry_definition_id,
            status: dto.status,
            source: dto.source,
            started_at: dto.started_at,
            ended_at: dto.ended_at,
            total_duration_seconds: dto.total_duration_seconds,
            context_json: dto.context_json,
            version: dto.version,
            created_at: dto.created_at,
            updated_at: dto.updated_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct AdminTelemetrySessionPageResponse {
    pub items: Vec<AdminTelemetrySessionResponse>,
    pub page: u32,
    pub page_size: u32,
    pub total: i64,
}

impl From<AdminTelemetrySessionPageDto> for AdminTelemetrySessionPageResponse {
    fn from(dto: AdminTelemetrySessionPageDto) -> Self {
        Self {
            items: dto.items.into_iter().map(Into::into).collect(),
            page: dto.page,
            page_size: dto.page_size,
            total: dto.total,
        }
    }
}
