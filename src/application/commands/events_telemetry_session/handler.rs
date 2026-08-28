// src/application/commands/events_telemetry_session/handler.rs

use std::sync::Arc;

use anyhow::{anyhow, Result};

use crate::{
    application::{
        dto::telemetry_session_dto::TelemetrySessionDto,
        mappers::telemetry_session_mapper::TelemetrySessionMapper,
        ports::event_bus::EventBus,
    },
    domain::telemetry_session::{
        state::TelemetrySessionState,
        repository::TelemetrySessionRepository,
    },
    domain::telemetry_session::entities::timeline_entry::TimelineEntry,
    domain::telemetry_session::repositories::timeline_entry_repository::TimelineEntryRepository,
};

use super::command::EventsTelemetrySessionCommand;

#[derive(Clone)]
pub struct EventsTelemetrySessionHandler {

    repository: Arc<dyn TelemetrySessionRepository>,

    timeline_repository: Arc<dyn TimelineEntryRepository>,

    event_bus: Arc<dyn EventBus>,
}

impl EventsTelemetrySessionHandler {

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
        command: EventsTelemetrySessionCommand,
    ) -> Result<TelemetrySessionDto> {

        let session =
            self.repository
                .find_by_id(command.session_id)
                .await?
                .ok_or_else(|| anyhow!("session not found"))?;

        if session.state != TelemetrySessionState::Active {
            return Err(anyhow!("telemetry session is not active"));
        }

        let timeline_entry = TimelineEntry::new(
            command.session_id,
            command.event_type,
            command.occurred_at,
            command.application_name,
         //   command.window_title,
            command.url,
            command.domain,
            None,
        );

        self.timeline_repository
            .save(&timeline_entry)
            .await?;

        Ok(
            TelemetrySessionMapper::to_dto(&session)
        )
    }
}
