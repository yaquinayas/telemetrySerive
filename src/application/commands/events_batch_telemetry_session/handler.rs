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

use super::command::EventsBatchTelemetrySessionCommand;

#[derive(Clone)]
pub struct EventsBatchTelemetrySessionHandler {

    repository: Arc<dyn TelemetrySessionRepository>,

    timeline_repository: Arc<dyn TimelineEntryRepository>,

    event_bus: Arc<dyn EventBus>,
}

impl EventsBatchTelemetrySessionHandler {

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
        command: EventsBatchTelemetrySessionCommand,
    ) -> Result<TelemetrySessionDto> {

        let session =
            self.repository
                .find_by_id(command.session_id)
                .await?
                .ok_or_else(|| anyhow!("session not found"))?;

        if session.state != TelemetrySessionState::Active {
            return Err(anyhow!("telemetry session is not active"));
        }

        for event in command.events {

            let timeline_entry = TimelineEntry::new(
                command.session_id,
                event.event_type,
                event.occurred_at,
                event.application_name,
            //   command.window_title,
                event.url,
                event.domain,
                event.metadata_json,
            );

            self.timeline_repository
                .save(&timeline_entry)
                .await?;
        }

        Ok(
            TelemetrySessionMapper::to_dto(&session)
        )
    }
}
