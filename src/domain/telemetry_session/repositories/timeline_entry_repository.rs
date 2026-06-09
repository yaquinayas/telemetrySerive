use async_trait::async_trait;
use uuid::Uuid;
use anyhow::Result;


use crate::domain::telemetry_session::entities::timeline_entry::TimelineEntry;

#[async_trait]
pub trait TimelineEntryRepository: Send + Sync {

    async fn save(
        &self,
        entry: &TimelineEntry,
    ) -> Result<()>;

}