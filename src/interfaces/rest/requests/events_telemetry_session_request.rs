use serde::Deserialize;
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::domain::telemetry_session::value_objects::{
    session_context::SessionContext,
    session_source::SessionSource,
};

#[derive(Debug, Deserialize)]
pub struct EventsTelemetrySessionRequest {

    pub teacher_id: Uuid,
    pub event_type: String,
    pub occurred_at: DateTime<Utc>,
    pub application_name: String,
   // pub window_title: Option<String>,
    pub url: Option<String>,
    pub domain: Option<String>,

}