use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};

use crate::interfaces::rest::responses::error_response::ErrorResponse;

pub fn internal_error_response() -> Response {

    let body =
        ErrorResponse {

            code:
                "internal_server_error".to_string(),

            message:
                "unexpected error".to_string(),

            correlation_id: None,
        };

    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(body),
    )
        .into_response()
}