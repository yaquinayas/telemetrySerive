use crate::{
    domain::telemetry_session::{
        aggregate::TelemetrySession,
        errors::TelemetrySessionError,
        state::TelemetrySessionState,
        value_objects::{
            session_context::SessionContext,
            session_source::SessionSource,
        },
    },
    infrastructure::persistence::postgres::models::telemetry_session_model::TelemetrySessionModel,
};

pub struct TelemetrySessionPersistenceMapper;

impl TelemetrySessionPersistenceMapper {

    pub fn to_domain(
        model: TelemetrySessionModel,
    ) -> Result<TelemetrySession, TelemetrySessionError> {

        let state =
            TelemetrySessionState::from_str(&model.status)
                .ok_or(
                    TelemetrySessionError::InvalidStateTransition
                )?;

        let source =
            SessionSource::from_str(&model.source)
                .ok_or(
                    TelemetrySessionError::InvalidSource
                )?;

        let context: SessionContext =
            serde_json::from_value(model.context_json)
                .map_err(
                    |_| TelemetrySessionError::InvalidContext
                )?;

        Ok(
            TelemetrySession::rehydrate(
                model.id,
                model.teacher_id,
                model.telemetry_definition_id,
                state,
                source,
                context,
                model.started_at,
                model.ended_at,
                model.total_duration_seconds,
                model.version,
                model.created_at,
                model.updated_at,
            )
        )
    }

    pub fn to_model(
        aggregate: &TelemetrySession,
    ) -> Result<TelemetrySessionModel, TelemetrySessionError> {

        Ok(
            TelemetrySessionModel {

                id: aggregate.id,

                teacher_id:
                    aggregate.teacher_id,

                telemetry_definition_id:
                    aggregate.telemetry_definition_id,

                status:
                    aggregate
                        .state
                        .as_str()
                        .to_string(),

                source:
                    aggregate
                        .source
                        .as_str()
                        .to_string(),

                started_at:
                    aggregate.started_at,

                ended_at:
                    aggregate.ended_at,

                total_duration_seconds:
                    aggregate.total_duration_seconds,

                context_json:
                    serde_json::to_value(
                        &aggregate.context
                    )
                    .map_err(
                        |_| TelemetrySessionError::InvalidContext
                    )?,

                version:
                    aggregate.version,

                created_at:
                    aggregate.created_at,

                updated_at:
                    aggregate.updated_at,
            }
        )
    }
}