use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct EventsBatchTelemetrySessionResponse {
    pub batch_id: Uuid,
    pub status: String,
    pub telemetry_session_id: Uuid,
    pub session_id: Uuid,
    pub teacher_id: Uuid,
    pub telemetry_definition_id: Uuid,
}
