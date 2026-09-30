mod application;
mod domain;
mod infrastructure;
mod interfaces;
mod shared;
mod bootstrap;

use dotenvy::dotenv;
use std::env;
use std::sync::Arc;

use axum::Router;


use anyhow::{anyhow, Result};
use sqlx::postgres::PgPoolOptions;
use crate::interfaces::rest::routes::routes::create_routes;
use crate::interfaces::rest::state::app_state::AppState;
use crate::bootstrap::dependency_container::DependencyContainer;
use crate::infrastructure::auth::jwt::JwtRs256Validator;
use crate::interfaces::rest::middlewares::admin_auth::AdminAuthState;



#[tokio::main]
async fn main() -> Result<()> {
    
    dotenv().ok();
    
    let database_url =
    env::var("DATABASE_URL")//DATABASE_URL
        .expect("DATABASE_URL must be set");

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await?;

    let container =
        DependencyContainer::build(pool);

    let state = AppState {
        start_telemetry_session_handler: container.start_telemetry_session_handler,
        complete_telemetry_session_handler: container.complete_telemetry_session_handler,
        events_telemetry_session_handler: container.events_telemetry_session_handler,
        events_batch_telemetry_session_handler: container.events_batch_telemetry_session_handler,
        get_telemetry_session_handler: container.get_telemetry_session_handler,
        list_telemetry_sessions_handler: container.list_telemetry_sessions_handler,
        get_admin_telemetry_session_handler: container.get_admin_telemetry_session_handler,
        list_admin_timeline_entries_handler: container.list_admin_timeline_entries_handler,
        timeline_repositoty: container.timeline_repository,
    };

    let public_key_path = env::var("JWT_PUBLIC_PEM_PATH")
        .expect("JWT_PUBLIC_PEM_PATH must be set");
    let public_key = std::fs::read(&public_key_path)?;
    let token_validator = Arc::new(
        JwtRs256Validator::from_pem(&public_key)
            .map_err(|error| anyhow!(error.to_string()))?
    );
    let admin_permission_id = env::var("ADMIN_PERMISSION_ID")
        .expect("ADMIN_PERMISSION_ID must be set");
    if admin_permission_id.trim().is_empty() {
        return Err(anyhow!("ADMIN_PERMISSION_ID must not be empty"));
    }
    let admin_auth = AdminAuthState::new(token_validator, admin_permission_id);

    let app = create_routes(admin_auth).with_state(state);
    let port: u16 = env::var("PORT")
        .or_else(|_| env::var("APP_PORT"))
        .unwrap_or_else(|_| "8080".to_string())
        .parse()
        .expect("PORT must be a valid number");

    let listener = tokio::net::TcpListener::bind(
        ("0.0.0.0",port) 
    )
    .await
    .unwrap();

    println!("Server running on port {}", port );

    axum::serve(listener, app)
        .await
        .unwrap();

    Ok(())
}
