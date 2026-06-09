use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::application::dto::telemetry_session_dto::TelemetrySessionDto;

#[derive(Debug, Serialize)]
pub struct TelemetrySessionResponse {

    pub id: Uuid,

    pub teacher_id: Uuid,

    pub telemetry_definition_id: Uuid,

    pub state: String,

    pub started_at: DateTime<Utc>,

    pub ended_at: Option<DateTime<Utc>>,

    pub total_duration_seconds: i64,
}

impl TelemetrySessionResponse {

    pub fn from_dto(
        dto: TelemetrySessionDto,
    ) -> Self {

        Self {

            id: dto.id,

            teacher_id: dto.teacher_id,

            telemetry_definition_id:
                dto.telemetry_definition_id,

            state: dto.state,

            started_at: dto.started_at,

            ended_at: dto.ended_at,

            total_duration_seconds:
                dto.total_duration_seconds,
        }
    }
}