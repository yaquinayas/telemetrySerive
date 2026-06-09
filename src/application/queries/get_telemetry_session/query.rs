use uuid::Uuid;

#[derive(Debug)]
pub struct GetTelemetrySessionQuery {
    pub session_id: Uuid,
}