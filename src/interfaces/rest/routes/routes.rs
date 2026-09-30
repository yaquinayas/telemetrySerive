
use axum::{
    middleware,
    routing::{get, post},
    Router,
};
use tower_http::cors::{Any, CorsLayer};
use axum::http::{Method, header};

use crate::{
   
    interfaces::rest::{
        controllers::telemetry_session_controller::start_telemetry_session,
        controllers::telemetry_session_controller::events_telemetry_session,
        controllers::telemetry_session_controller::events_batch_telemetry_session,
        controllers::telemetry_session_controller::complete_telemetry_session,
        controllers::telemetry_session_controller::get_telemetry_session,
        controllers::health_controller::health,
        state::app_state::AppState,
    },
};

use crate::interfaces::rest::handlers::start_telemetry_session_handler::start_telemetry_session_handler;
use crate::interfaces::rest::handlers::complete_telemetry_session_handler::complete_telemetry_session_handler;
use crate::interfaces::rest::handlers::events_telemetry_session_handler::events_telemetry_session_handler;
use crate::interfaces::rest::handlers::get_telemetry_session_handler::get_telemetry_session_handler;
use crate::interfaces::rest::handlers::events_batch_telemetry_session_handler::events_batch_telemetry_session_handler;
use crate::interfaces::rest::handlers::admin_telemetry_session_handler::{
    get_admin_telemetry_session_handler,
    list_admin_timeline_entries_handler,
    list_telemetry_sessions_handler,
};
use crate::interfaces::rest::middlewares::admin_auth::{
    AdminAuthState,
    require_admin_permission,
};

pub fn create_routes(admin_auth: AdminAuthState) -> Router<AppState> {
    
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([
        Method::GET,
        Method::POST,
        Method::PUT,
        Method::DELETE,
        Method::OPTIONS,
    ])
    .allow_headers([
        header::AUTHORIZATION,
        header::CONTENT_TYPE,
    ]);
    
    let admin_routes = Router::new()
        .route(
            "/admin/telemetry_sessions",
            get(list_telemetry_sessions_handler),
        )
        .route(
            "/admin/telemetry_sessions/{session_id}",
            get(get_admin_telemetry_session_handler),
        )
        .route(
            "/admin/telemetry_sessions/{session_id}/timeline",
            get(list_admin_timeline_entries_handler),
        )
        .route_layer(middleware::from_fn_with_state(
            admin_auth,
            require_admin_permission,
        ));

    Router::new()
        .merge(admin_routes)
        .route(
            "/telemetry_sessions/start",
            post(start_telemetry_session_handler),
        )
        .route(
            "/telemetry_sessions/{session_id}/events",
            post(events_telemetry_session_handler),
        )
        .route(
            "/telemetry_sessions/{session_id}/complete",
            post(complete_telemetry_session_handler),
        )
        .route(
            "/telemetry_sessions/{session_id}",
            get(get_telemetry_session_handler),
        )
        .route(
            "/telemetry_sessions/{session_id}/events/batch",
            post(events_batch_telemetry_session_handler),
        )
        .route(
            "/health",
            get(health),
        )
        .layer(cors)
        
        
}
