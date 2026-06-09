use anyhow::Result;
use async_trait::async_trait;

use crate::domain::telemetry_session::events::TelemetrySessionEvent;

#[async_trait]
pub trait EventBus: Send + Sync {

    async fn publish(
        &self,
        event: TelemetrySessionEvent,
    ) -> Result<()>;

    async fn publish_all(
        &self,
        events: Vec<TelemetrySessionEvent>,
    ) -> Result<()>;
}