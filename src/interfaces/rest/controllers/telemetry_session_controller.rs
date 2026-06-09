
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
            events_telemetry_session::command::EventsTelemetrySessionCommand,
            start_telemetry_session::command::StartTelemetrySessionCommand,
        },
        queries::get_telemetry_session::query::GetTelemetrySessionQuery,
    },
    interfaces::rest::{
        requests::events_telemetry_session_request::EventsTelemetrySessionRequest,
        requests::start_telemetry_session_request::StartTelemetrySessionRequest,
        responses::telemetry_session_response::TelemetrySessionResponse,
        state::app_state::AppState,
    },
};

pub async fn start_telemetry_session(

    State(state): State<AppState>,

    Json(request):
        Json<StartTelemetrySessionRequest>,
)
-> Result<Json<TelemetrySessionResponse>, AppError> {
  
    println!("Received start telemetry session request rest controller");
    
    let command =
        StartTelemetrySessionCommand {

            teacher_id:
                request.teacher_id,

            telemetry_definition_id:
                request.telemetry_definition_id,

            source:
                request.source,

            context:
                request.context,

            
        };

    let dto =
        state
            .start_telemetry_session_handler
            .handle(command)
            .await?;

    Ok(
        Json(
            TelemetrySessionResponse::from_dto(dto)
        )
    )
}

pub async fn events_telemetry_session(
    State(state): State<AppState>,
    Path(session_id): Path<Uuid>,
    Json(request): Json<EventsTelemetrySessionRequest>,
) -> Result<Json<TelemetrySessionResponse>, AppError> {

    let command =
        EventsTelemetrySessionCommand {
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
    Ok(
        Json(
            TelemetrySessionResponse::from_dto(dto)
        )
    )
}

pub async fn complete_telemetry_session(
    State(state): State<AppState>,
    Path(session_id): Path<Uuid>,
) -> Result<Json<TelemetrySessionResponse>, AppError> {

    let command =
        CompleteTelemetrySessionCommand {
            session_id,
        };

    let dto = state
        .complete_telemetry_session_handler
        .handle(command)
        .await?;
    Ok(
        Json(
            TelemetrySessionResponse::from_dto(dto)
        )
    )
}

pub async fn get_telemetry_session(
    State(state): State<AppState>,
    Path(session_id): Path<Uuid>,
) -> Json<TelemetrySessionResponse> {

    let query =
        GetTelemetrySessionQuery {
            session_id,
        };

    let dto =
        state
            .get_telemetry_session_handler
            .handle(query)
            .await
            .unwrap();

    Json(
        TelemetrySessionResponse::from_dto(dto)
    )
}