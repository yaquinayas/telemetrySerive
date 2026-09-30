// src/application/commands/events_telemetry_session/handler.rs

use std::sync::Arc;

use anyhow::{anyhow, Result};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    application::{
        dto::telemetry_session_dto::TelemetrySessionDto,
        mappers::telemetry_session_mapper::TelemetrySessionMapper, ports::event_bus::EventBus,
    },
    domain::telemetry_session::entities::timeline_entry::TimelineEntry,
    domain::telemetry_session::repositories::timeline_entry_repository::{
        BatchSaveResult, TimelineEntryRepository,
    },
    domain::telemetry_session::{
        repository::TelemetrySessionRepository, state::TelemetrySessionState,
    },
};

use super::command::EventsBatchTelemetrySessionCommand;

pub struct EventsBatchTelemetrySessionResult {
    pub batch_id: Uuid,
    pub status: BatchProcessingStatus,
    pub session: TelemetrySessionDto,
}

pub enum BatchProcessingStatus {
    Processed,
    AlreadyProcessed,
}

impl BatchProcessingStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Processed => "processed",
            Self::AlreadyProcessed => "already_processed",
        }
    }
}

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
    ) -> Result<EventsBatchTelemetrySessionResult> {
        let session = self
            .repository
            .find_by_id(command.session_id)
            .await?
            .ok_or_else(|| anyhow!("session not found"))?;

        if session.state != TelemetrySessionState::Active {
            return Err(anyhow!("telemetry session is not active"));
        }

        let payload_hash = calculate_payload_hash(&command.events)?;
        let entries = command
            .events
            .into_iter()
            .map(|event| {
                TimelineEntry::new(
                    command.session_id,
                    event.event_type,
                    event.occurred_at,
                    event.application_name,
                    event.url,
                    event.domain,
                    event.metadata_json,
                )
            })
            .collect::<Vec<_>>();

        let save_result = self
            .timeline_repository
            .save_batch(
                command.batch_id,
                command.session_id,
                &payload_hash,
                &entries,
            )
            .await?;

        let status = match save_result {
            BatchSaveResult::Processed => BatchProcessingStatus::Processed,
            BatchSaveResult::AlreadyProcessed => BatchProcessingStatus::AlreadyProcessed,
        };

        Ok(EventsBatchTelemetrySessionResult {
            batch_id: command.batch_id,
            status,
            session: TelemetrySessionMapper::to_dto(&session),
        })
    }
}

fn calculate_payload_hash(events: &[super::command::TelemetryEventCommand]) -> Result<String> {
    let payload = serde_json::to_vec(events)?;
    Ok(format!("{:x}", Sha256::digest(payload)))
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};

    use super::calculate_payload_hash;
    use crate::application::commands::events_batch_telemetry_session::command::TelemetryEventCommand;

    fn event(event_type: &str) -> TelemetryEventCommand {
        TelemetryEventCommand {
            event_type: event_type.to_string(),
            occurred_at: Utc.with_ymd_and_hms(2026, 9, 30, 12, 0, 0).unwrap(),
            application_name: "browser".to_string(),
            url: Some("https://example.com".to_string()),
            domain: Some("example.com".to_string()),
            metadata_json: None,
        }
    }

    #[test]
    fn identical_payloads_have_the_same_hash() {
        let first = calculate_payload_hash(&[event("page_view")]).unwrap();
        let retry = calculate_payload_hash(&[event("page_view")]).unwrap();

        assert_eq!(first, retry);
    }

    #[test]
    fn different_payloads_have_different_hashes() {
        let first = calculate_payload_hash(&[event("page_view")]).unwrap();
        let reused_batch = calculate_payload_hash(&[event("click")]).unwrap();

        assert_ne!(first, reused_batch);
    }
}
