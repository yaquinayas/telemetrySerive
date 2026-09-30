use axum::extract::{Path, State};
use axum::Json;

use uuid::Uuid;

use crate::interfaces::rest::state::app_state::AppState;
use crate::{
    application::dto,
    interfaces::rest::{
        errors::app_error::AppError,
        requests::events_batch_telemetry_session_request::EventsBatchTelemetrySessionRequest,
        responses::events_batch_telemetry_session_response::EventsBatchTelemetrySessionResponse,
    },
};

use crate::application::commands::events_batch_telemetry_session::command::EventsBatchTelemetrySessionCommand;
use crate::application::commands::events_batch_telemetry_session::command::TelemetryEventCommand;

pub async fn events_batch_telemetry_session_handler(
    State(state): State<AppState>,
    Path(session_id): Path<Uuid>,
    Json(request): Json<EventsBatchTelemetrySessionRequest>,
) -> Result<Json<EventsBatchTelemetrySessionResponse>, AppError> {
    let command = EventsBatchTelemetrySessionCommand {
        batch_id: request.batch_id,
        session_id: session_id,
        teacher_id: request.teacher_id,
        events: request
            .events
            .into_iter()
            .map(|event| TelemetryEventCommand {
                event_type: event.event_type,
                occurred_at: event.occurred_at,
                application_name: event.application_name,
                url: event.url,
                domain: event.domain,
                metadata_json: event.metadata_json,
            })
            .collect(),
    };
    let result = state
        .events_batch_telemetry_session_handler
        .handle(command)
        .await?;
    let dto = result.session;

    let response = EventsBatchTelemetrySessionResponse {
        batch_id: result.batch_id,
        session_id: dto.id,
        teacher_id: dto.teacher_id,
        telemetry_session_id: dto.telemetry_session_id,
        telemetry_definition_id: dto.telemetry_definition_id,
        status: result.status.as_str().to_string(),
    };
    Ok(Json(response))
}
