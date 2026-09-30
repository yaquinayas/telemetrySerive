use crate::interfaces::rest::errors::app_error::AppError;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};

use uuid::Uuid;

use crate::{
    application::{
        commands::{
            complete_telemetry_session::command::CompleteTelemetrySessionCommand,
            events_batch_telemetry_session::command::EventsBatchTelemetrySessionCommand,
            events_batch_telemetry_session::command::TelemetryEventCommand,
            events_telemetry_session::command::EventsTelemetrySessionCommand,
            start_telemetry_session::command::StartTelemetrySessionCommand,
        },
        queries::get_telemetry_session::query::GetTelemetrySessionQuery,
    },
    interfaces::rest::{
        requests::events_batch_telemetry_session_request::EventsBatchTelemetrySessionRequest,
        requests::events_telemetry_session_request::EventsTelemetrySessionRequest,
        requests::start_telemetry_session_request::StartTelemetrySessionRequest,
        responses::events_batch_telemetry_session_response::EventsBatchTelemetrySessionResponse,
        responses::telemetry_session_response::TelemetrySessionResponse,
        state::app_state::AppState,
    },
};

pub async fn start_telemetry_session(
    State(state): State<AppState>,

    Json(request): Json<StartTelemetrySessionRequest>,
) -> Result<Json<TelemetrySessionResponse>, AppError> {
    println!("Received start telemetry session request rest controller");

    let command = StartTelemetrySessionCommand {
        teacher_id: request.teacher_id,

        telemetry_definition_id: request.telemetry_definition_id,

        source: request.source,

        context: request.context,
    };

    let dto = state
        .start_telemetry_session_handler
        .handle(command)
        .await?;

    Ok(Json(TelemetrySessionResponse::from_dto(dto)))
}

pub async fn events_telemetry_session(
    State(state): State<AppState>,
    Path(session_id): Path<Uuid>,
    Json(request): Json<EventsTelemetrySessionRequest>,
) -> Result<Json<TelemetrySessionResponse>, AppError> {
    let command = EventsTelemetrySessionCommand {
        session_id,
        event_type: request.event_type,
        occurred_at: request.occurred_at,
        application_name: request.application_name,
        // window_title: request.window_title,
        url: request.url,
        domain: request.domain,
    };

    let dto = state
        .events_telemetry_session_handler
        .handle(command)
        .await?;
    Ok(Json(TelemetrySessionResponse::from_dto(dto)))
}

pub async fn events_batch_telemetry_session(
    State(state): State<AppState>,
    Path(session_id): Path<Uuid>,
    Json(request): Json<EventsBatchTelemetrySessionRequest>,
) -> Result<Json<EventsBatchTelemetrySessionResponse>, AppError> {
    let command = EventsBatchTelemetrySessionCommand {
        batch_id: request.batch_id,
        session_id,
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

pub async fn complete_telemetry_session(
    State(state): State<AppState>,
    Path(session_id): Path<Uuid>,
) -> Result<Json<TelemetrySessionResponse>, AppError> {
    let command = CompleteTelemetrySessionCommand { session_id };

    let dto = state
        .complete_telemetry_session_handler
        .handle(command)
        .await?;
    Ok(Json(TelemetrySessionResponse::from_dto(dto)))
}

pub async fn get_telemetry_session(
    State(state): State<AppState>,
    Path(session_id): Path<Uuid>,
) -> Json<TelemetrySessionResponse> {
    let query = GetTelemetrySessionQuery { session_id };

    let dto = state
        .get_telemetry_session_handler
        .handle(query)
        .await
        .unwrap();

    Json(TelemetrySessionResponse::from_dto(dto))
}
