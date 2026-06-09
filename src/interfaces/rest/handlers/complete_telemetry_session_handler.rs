use axum::{

    extract::{Path, State},

};
use axum::Json;

use uuid::Uuid;

use crate::{interfaces::rest::{
    errors::app_error::AppError, requests::complete_telemetry_session_request::CompleteTelemetrySessionRequest, responses::complete_telemetry_session_response::CompleteTelemetrySessionResponse
}};
use crate::interfaces::rest::state::app_state::AppState;

use crate::application::commands::complete_telemetry_session::command::CompleteTelemetrySessionCommand;


pub async fn complete_telemetry_session_handler(

    State(state): State<AppState>,
    Path(session_id): Path<Uuid>,
    Json(request): Json<CompleteTelemetrySessionRequest>,

) -> Result<
    Json<
    CompleteTelemetrySessionResponse>, 
    AppError,> {
        println!("Received request to complete session {}, request: {:?}", session_id, request);

    let command = CompleteTelemetrySessionCommand {
        session_id: session_id,
    };
    println!("Created command to complete session {}, command: {:?}", session_id, command);
    let dto = state.complete_telemetry_session_handler.handle(command).await?;
    println!("Session completed successfully, session_id: {}", dto.id);
    let response = 
        CompleteTelemetrySessionResponse {
            session_id: dto.id,
            teacher_id: dto.teacher_id,
            telemetry_definition_id: dto.telemetry_definition_id,
            status: dto.state, // Placeholder, replace with actual status
        };println!("Created response for completed session {}, response: {:?}", session_id, response);
    Ok(Json(response))
}