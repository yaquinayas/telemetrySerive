use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct CompleteTelemetrySessionResponse {
    pub session_id: Uuid,
    pub teacher_id: Uuid,
    pub telemetry_definition_id: Uuid,
    pub status: String,
}