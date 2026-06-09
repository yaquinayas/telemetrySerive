use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct SessionEvidence {
    pub id: Uuid,
    pub evidence_type: String,
    pub reference: String,
    pub uploaded_at: DateTime<Utc>,
}