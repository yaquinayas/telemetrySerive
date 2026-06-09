use uuid::Uuid;

#[derive(Debug)]
pub struct CompleteTelemetrySessionCommand {
    pub session_id: Uuid,
}