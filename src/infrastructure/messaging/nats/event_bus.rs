use anyhow::Result;
use async_trait::async_trait;

use crate::{
    application::ports::event_bus::EventBus,
    domain::telemetry_session::events::TelemetrySessionEvent,
};

pub struct NatsEventBus;

impl NatsEventBus {

    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl EventBus for NatsEventBus {

    async fn publish(
        &self,
        event: TelemetrySessionEvent,
    ) -> Result<()> {

        // TODO:
        // serializar evento y publicar en NATS

        println!(
            "Publishing event: {:?}",
            event
        );

        Ok(())
    }

    async fn publish_all(
        &self,
        events: Vec<TelemetrySessionEvent>,
    ) -> Result<()> {

        for event in events {
            self.publish(event).await?;
        }

        Ok(())
    }
}