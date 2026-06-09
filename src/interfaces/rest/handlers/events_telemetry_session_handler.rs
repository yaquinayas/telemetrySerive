use axum::{

    extract::{Path, State},

};
use axum::Json;

use uuid::Uuid;

use crate::{application::dto, interfaces::rest::{
    errors::app_error::AppError, requests::events_telemetry_session_request::EventsTelemetrySessionRequest, responses::events_telemetry_session_response::EventsTelemetrySessionResponse
}};
use crate::interfaces::rest::state::app_state::AppState;

use crate::application::commands::events_telemetry_session::command::EventsTelemetrySessionCommand;


pub async fn events_telemetry_session_handler(

    State(state): State<AppState>,
    Path(session_id): Path<Uuid>,
    Json(request): Json<EventsTelemetrySessionRequest>,

) -> Result<
    Json<
    EventsTelemetrySessionResponse>, 
    AppError,> {

    let command = EventsTelemetrySessionCommand {
        session_id: session_id,
        event_type: request.event_type,
        occurred_at: request.occurred_at,
        application_name: request.application_name,
    //    window_title: request.window_title,
        url: request.url,
        domain: request.domain,
        
    };
    let dto = state.events_telemetry_session_handler.handle(command).await?;

    let response = 
        EventsTelemetrySessionResponse {
            session_id: dto.id,
            teacher_id: dto.teacher_id,
            telemetry_session_id: dto.telemetry_session_id,
            telemetry_definition_id: dto.telemetry_definition_id,
            status: "Event recorded successfully".to_string(),
            
        };
    Ok(Json(response))
}