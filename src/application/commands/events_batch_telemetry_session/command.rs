use chrono::{DateTime, Utc};
use uuid::Uuid;

pub struct TelemetryEventCommand {


    pub event_type: String,

    pub occurred_at: DateTime<Utc>,

    pub application_name: String,

    pub url: Option<String>,

    pub domain: Option<String>,
}
pub struct EventsBatchTelemetrySessionCommand {

    pub session_id: Uuid,
    pub teacher_id: Uuid,
    pub events: Vec<TelemetryEventCommand>,
}