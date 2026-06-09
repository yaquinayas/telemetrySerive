use serde::Deserialize;
use uuid::Uuid;

use crate::domain::telemetry_session::value_objects::{
    session_context::SessionContext,
    session_source::SessionSource,
};

#[derive(Debug, Deserialize)]
pub struct CompleteTelemetrySessionRequest {

    pub teacher_id: Uuid,

}