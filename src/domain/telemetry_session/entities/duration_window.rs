use chrono::{DateTime, Utc};

#[derive(Debug, Clone)]
pub struct DurationWindow {
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
}