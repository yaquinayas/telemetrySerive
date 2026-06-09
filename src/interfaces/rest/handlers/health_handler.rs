use axum::{
    http::StatusCode,
    Json,
};

use serde::Serialize;

#[derive(Serialize)]
pub struct HealthResponse {
    status: String,
}

pub async fn health_handler() -> (
    StatusCode,
    Json<HealthResponse>,
) {
    (
        StatusCode::OK,
        Json(
            HealthResponse {
                status: "ok1".to_string(),
            }
        ),
    )
}