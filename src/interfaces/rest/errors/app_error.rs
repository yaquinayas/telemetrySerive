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
        let body = Json(ErrorResponse {
            error: self.message,
        });

        (self.status_code, body).into_response()
    }
}

impl From<anyhow::Error> for AppError {
    fn from(error: anyhow::Error) -> Self {
        if matches!(
            error.downcast_ref::<crate::domain::telemetry_session::errors::TelemetrySessionError>(),
            Some(crate::domain::telemetry_session::errors::TelemetrySessionError::TeacherSessionMismatch)
        ) {
            return AppError {
                message: error.to_string(),
                status_code: StatusCode::CONFLICT,
            };
        }

        if error.downcast_ref::<
            crate::domain::telemetry_session::repositories::timeline_entry_repository::BatchPayloadConflict
        >().is_some() {
            return AppError {
                message: error.to_string(),
                status_code: StatusCode::CONFLICT,
            };
        }

        AppError {
            message: error.to_string(),
            status_code: StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

    use super::AppError;
    use crate::domain::telemetry_session::errors::TelemetrySessionError;
    use crate::domain::telemetry_session::repositories::timeline_entry_repository::BatchPayloadConflict;

    #[test]
    fn batch_payload_conflict_maps_to_http_conflict() {
        let error = AppError::from(anyhow::Error::new(BatchPayloadConflict));

        assert_eq!(error.status_code, StatusCode::CONFLICT);
    }

    #[test]
    fn teacher_session_mismatch_maps_to_http_conflict() {
        let error = AppError::from(anyhow::Error::new(
            TelemetrySessionError::TeacherSessionMismatch,
        ));

        assert_eq!(error.status_code, StatusCode::CONFLICT);
        assert_eq!(error.message, "teacher_id does not match telemetry session");
    }
}
