use serde::Deserialize;
use uuid::Uuid;

use crate::domain::telemetry_session::value_objects::{
    session_context::SessionContext,
    session_source::SessionSource,
};

#[derive(Debug, Deserialize)]
pub struct StartTelemetrySessionRequest {

    pub teacher_id: Uuid,
    pub telemetry_definition_id: Uuid,
    pub source: SessionSource,
    pub context: SessionContext,

}