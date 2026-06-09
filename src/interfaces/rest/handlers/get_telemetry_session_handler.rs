use async_nats::rustls::NamedGroup::secp256r1;
use axum::{

    extract::{Path, State},

    http::StatusCode,

    Json,

};

use uuid::Uuid;

use crate::{

    application::queries::get_telemetry_session::query::GetTelemetrySessionQuery,

    interfaces::rest::{

        responses::telemetry_session_response::TelemetrySessionResponse,

        state::app_state::AppState,

    },

};
use crate::application::queries::get_telemetry_session::handler::GetTelemetrySessionHandler;

pub async fn get_telemetry_session_handler(

    State(state): State<AppState>,
    Path(session_id): Path<Uuid>,

) -> Result<Json<TelemetrySessionResponse>, StatusCode> {

    let query =

        GetTelemetrySessionQuery {

            session_id,

        };

    let dto =

            state.get_telemetry_session_handler

            .handle(query)

            .await

            .map_err(|_| StatusCode::NOT_FOUND)?;

    Ok(

        Json(

            TelemetrySessionResponse::from_dto(dto)

        )

    )

}