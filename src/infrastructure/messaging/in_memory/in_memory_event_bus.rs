use anyhow::Result;
use async_trait::async_trait;

use crate::{
    application::ports::event_bus::EventBus,
    //shared::domain::event::DomainEvent,
    domain::telemetry_session::events::TelemetrySessionEvent,
};

pub struct InMemoryEventBus;

impl InMemoryEventBus {

    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl EventBus for InMemoryEventBus {

    async fn publish(
        &self,
        //event: Box<dyn DomainEvent>,
        event: TelemetrySessionEvent,
    ) -> Result<()> {

        println!(
            "Publishing event: {:?}",
            event
        );

        Ok(())
    }
    async fn publish_all(
        &self,
        //events: Vec<Box<dyn DomainEvent>>,
        events: Vec<TelemetrySessionEvent>,  
    ) -> Result<()> {

        println!(
            "Publishing {} events",
            events.len(),
        );

        Ok(())
    }
}