use anyhow::Result;
use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::telemetry_session::entities::timeline_entry::TimelineEntry;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatchSaveResult {
    Processed,
    AlreadyProcessed,
}

#[derive(Debug, thiserror::Error)]
#[error("batch_id was already used with different content")]
pub struct BatchPayloadConflict;

#[async_trait]
pub trait TimelineEntryRepository: Send + Sync {
    async fn save(&self, entry: &TimelineEntry) -> Result<()>;

    async fn save_batch(
        &self,
        batch_id: Uuid,
        telemetry_session_id: Uuid,
        payload_hash: &str,
        entries: &[TimelineEntry],
    ) -> Result<BatchSaveResult>;
}
