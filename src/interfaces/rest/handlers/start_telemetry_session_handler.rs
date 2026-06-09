
use axum::extract::State;
use axum::Json;

use uuid::Uuid;

use crate::interfaces::rest::errors::app_error::AppError;
use crate::interfaces::rest::state::app_state::AppState;
use crate::interfaces::rest::{
    requests::start_telemetry_session_request::StartTelemetrySessionRequest,
    responses::start_telemetry_session_response::StartTelemetrySessionResponse,
};
use crate::application::commands::start_telemetry_session::command::StartTelemetrySessionCommand;

pub async fn start_telemetry_session_handler(
    State(state): State<AppState>,
    Json(request): Json<StartTelemetrySessionRequest>,
) -> 
    Result<
    Json<StartTelemetrySessionResponse>,
    AppError,>
 {
    let command = StartTelemetrySessionCommand {
        teacher_id: request.teacher_id,
        telemetry_definition_id:
            request.telemetry_definition_id,
        source: request.source,
        context: request.context,
    };
    let dto = state.start_telemetry_session_handler.handle(command).await?;
    println!("DTO: {:?}", dto);
    let response =
        StartTelemetrySessionResponse {
            session_id: dto.id,
            teacher_id: dto.teacher_id,
            telemetry_definition_id:
                dto.telemetry_definition_id,
            status: dto.state,
        };

    Ok(Json(response))
        

}