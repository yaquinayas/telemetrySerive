use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct LinkedResponse {
    pub response_id: Uuid,
    pub linked_at: DateTime<Utc>,
}