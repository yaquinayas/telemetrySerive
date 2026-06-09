use axum::{
    routing::{get, post},
    Router,
};

use crate::interfaces::rest::controllers::telemetry_session_controller::{
    start_telemetry_session,
    events_telemetry_session,
    complete_telemetry_session,
    get_telemetry_session,
};
//NO SE ESTA USANDO ESTAS RUTAS DE PAUSA Y REANUDACION, SE ELIMINARON POR AHORA
use crate::interfaces::rest::state::app_state::AppState;

pub fn create_routes() -> Router <AppState> {

    Router::new()
        .route(
            "/telemetry-sessions/start",
            post(start_telemetry_session),
        )
        .route(
            "/telemetry-sessions/:session_id/events",
            post(events_telemetry_session),
        )
        .route(
            "/telemetry-sessions/:session_id/complete",
            post(complete_telemetry_session),
        )
        .route(
            "/telemetry-sessions/:session_id",
            get(get_telemetry_session),
        )
}