use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    application::queries::{
        get_admin_telemetry_session::query::GetAdminTelemetrySessionQuery,
        list_admin_timeline_entries::query::ListAdminTimelineEntriesQuery,
        list_telemetry_sessions::query::ListTelemetrySessionsQuery,
    },
    interfaces::rest::{
        errors::app_error::AppError,
        responses::admin_telemetry_session_response::{
            AdminTelemetrySessionPageResponse, AdminTelemetrySessionResponse,
        },
        responses::admin_timeline_entry_response::AdminTimelineEntryPageResponse,
        state::app_state::AppState,
    },
};

fn default_page() -> u32 {
    1
}

#[derive(Debug, Deserialize)]
pub struct ListAdminTimelineEntriesParams {
    pub event_type: Option<String>,
    pub occurred_from: Option<DateTime<Utc>>,
    pub occurred_to: Option<DateTime<Utc>>,
    #[serde(default = "default_page")]
    pub page: u32,
    #[serde(default = "default_page_size")]
    pub page_size: u32,
}

fn default_page_size() -> u32 {
    20
}

#[derive(Debug, Deserialize)]
pub struct ListTelemetrySessionsParams {
    pub teacher_id: Option<Uuid>,
    pub status: Option<String>,
    pub started_from: Option<DateTime<Utc>>,
    pub started_to: Option<DateTime<Utc>>,
    #[serde(default = "default_page")]
    pub page: u32,
    #[serde(default = "default_page_size")]
    pub page_size: u32,
}

pub async fn list_telemetry_sessions_handler(
    State(state): State<AppState>,
    Query(params): Query<ListTelemetrySessionsParams>,
) -> Result<Json<AdminTelemetrySessionPageResponse>, AppError> {
    let query = ListTelemetrySessionsQuery {
        teacher_id: params.teacher_id,
        status: params.status.map(|value| value.to_uppercase()),
        started_from: params.started_from,
        started_to: params.started_to,
        page: params.page,
        page_size: params.page_size,
    };

    let query = query.validate().map_err(|error| AppError {
        message: error.to_string(),
        status_code: StatusCode::BAD_REQUEST,
    })?;

    let dto = state
        .list_telemetry_sessions_handler
        .handle(query)
        .await
        .map_err(AppError::from)?;

    Ok(Json(dto.into()))
}

pub async fn get_admin_telemetry_session_handler(
    State(state): State<AppState>,
    Path(session_id): Path<Uuid>,
) -> Result<Json<AdminTelemetrySessionResponse>, AppError> {
    let dto = state
        .get_admin_telemetry_session_handler
        .handle(GetAdminTelemetrySessionQuery { session_id })
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError {
            message: "telemetry session not found".to_string(),
            status_code: StatusCode::NOT_FOUND,
        })?;

    Ok(Json(dto.into()))
}

pub async fn list_admin_timeline_entries_handler(
    State(state): State<AppState>,
    Path(session_id): Path<Uuid>,
    Query(params): Query<ListAdminTimelineEntriesParams>,
) -> Result<Json<AdminTimelineEntryPageResponse>, AppError> {
    let query = ListAdminTimelineEntriesQuery {
        session_id,
        event_type: params.event_type,
        occurred_from: params.occurred_from,
        occurred_to: params.occurred_to,
        page: params.page,
        page_size: params.page_size,
    }
    .validate()
    .map_err(|error| AppError {
        message: error.to_string(),
        status_code: StatusCode::BAD_REQUEST,
    })?;

    let dto = state
        .list_admin_timeline_entries_handler
        .handle(query)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError {
            message: "telemetry session not found".to_string(),
            status_code: StatusCode::NOT_FOUND,
        })?;

    Ok(Json(dto.into()))
}
