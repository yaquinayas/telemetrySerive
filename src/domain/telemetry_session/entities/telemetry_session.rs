use chrono::{DateTime, Utc};
use uuid::Uuid;

pub struct TelemetrySession {
    //id: TelemetrySessionId,
    //user_id: UserId,
   // status: TelemetrySessionStatus,
    started_at: DateTime<Utc>,
    ended_at: Option<DateTime<Utc>>,
    version: u64,
}