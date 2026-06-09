use crate::{
    application::dto::telemetry_session_dto::TelemetrySessionDto,
    domain::telemetry_session::aggregate::TelemetrySession,
};

pub struct TelemetrySessionMapper;

impl TelemetrySessionMapper {

    pub fn to_dto(
        session: &TelemetrySession,
    ) -> TelemetrySessionDto {

        TelemetrySessionDto {

            id: session.id,

            teacher_id: session.teacher_id,

            telemetry_session_id: session.id,

            telemetry_definition_id:
                session.telemetry_definition_id,

            state:
                session
                    .state
                    .as_str()
                    .to_string(),

            source:
                session
                    .source
                    .as_str()
                    .to_string(),

            started_at:
                session.started_at,

            ended_at:
                session.ended_at,

            total_duration_seconds:
                session.total_duration_seconds,
        }
    }
}