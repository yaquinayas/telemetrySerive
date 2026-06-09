use std::sync::Arc;

use anyhow::Result;

use crate::{
    application::{
        ports::event_bus::EventBus,
        dto::telemetry_session_dto::TelemetrySessionDto,
        mappers::telemetry_session_mapper::TelemetrySessionMapper,
    },
    domain::telemetry_session::repository::TelemetrySessionRepository,
};
use crate::domain::telemetry_session::repositories::timeline_entry_repository::TimelineEntryRepository;
use super::command::CompleteTelemetrySessionCommand;


#[derive(Clone)]
pub struct CompleteTelemetrySessionHandler {
    repository: Arc<dyn TelemetrySessionRepository>,
    timeline_repository: Arc<dyn TimelineEntryRepository>,
    event_bus: Arc<dyn EventBus>,
}

impl CompleteTelemetrySessionHandler {

    pub fn new(
        repository: Arc<dyn TelemetrySessionRepository>,
        timeline_repository: Arc<dyn TimelineEntryRepository>,
        event_bus: Arc<dyn EventBus>,
    ) -> Self {
            Self {
            repository,
            timeline_repository,
            event_bus,
        }
    }

    pub async fn handle(
    &self,
    command: CompleteTelemetrySessionCommand,
) -> Result<TelemetrySessionDto> {

    let mut session =
        self.repository
            .find_by_id(command.session_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("session not found"))?;

    session.complete()?;

    self.repository
        .update(&session)
        .await?;

    let events = session.pull_events();

    self.event_bus
        .publish_all(events)
        .await?;

    Ok(
        TelemetrySessionMapper::to_dto(&session)
    )

    }
}
