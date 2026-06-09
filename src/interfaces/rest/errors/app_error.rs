use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};

use serde::Serialize;

#[derive(Debug)]
pub struct AppError {
    pub message: String,
    pub status_code: StatusCode,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

impl IntoResponse for AppError {

    fn into_response(self) -> Response {

        let body =
            Json(
                ErrorResponse {
                    error: self.message,
                }
            );

        (self.status_code, body)
            .into_response()
    }
}

impl From<anyhow::Error> for AppError {

    fn from(error: anyhow::Error) -> Self {

        AppError {
            message: error.to_string(),
            status_code:
                StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}