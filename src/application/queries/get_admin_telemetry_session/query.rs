use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct GetAdminTelemetrySessionQuery {
    pub session_id: Uuid,
}
