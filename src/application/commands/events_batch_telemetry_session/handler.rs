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
        errors::TelemetrySessionError, repository::TelemetrySessionRepository,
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

        if session.teacher_id != command.teacher_id {
            return Err(TelemetrySessionError::TeacherSessionMismatch.into());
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
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };

    use anyhow::Result;
    use async_trait::async_trait;
    use chrono::{TimeZone, Utc};
    use uuid::Uuid;

    use super::{
        calculate_payload_hash, BatchProcessingStatus, EventsBatchTelemetrySessionHandler,
    };
    use crate::{
        application::{
            commands::events_batch_telemetry_session::command::{
                EventsBatchTelemetrySessionCommand, TelemetryEventCommand,
            },
            ports::event_bus::EventBus,
        },
        domain::telemetry_session::{
            aggregate::TelemetrySession,
            entities::timeline_entry::TimelineEntry,
            errors::TelemetrySessionError,
            events::TelemetrySessionEvent,
            repositories::timeline_entry_repository::{BatchSaveResult, TimelineEntryRepository},
            repository::TelemetrySessionRepository,
            state::TelemetrySessionState,
            value_objects::{session_context::SessionContext, session_source::SessionSource},
        },
    };

    struct SessionRepository {
        session: TelemetrySession,
    }

    #[async_trait]
    impl TelemetrySessionRepository for SessionRepository {
        async fn save(&self, _session: &TelemetrySession) -> Result<()> {
            Ok(())
        }

        async fn update(&self, _session: &TelemetrySession) -> Result<()> {
            Ok(())
        }

        async fn find_by_id(&self, id: Uuid) -> Result<Option<TelemetrySession>> {
            Ok((self.session.id == id).then(|| self.session.clone()))
        }

        async fn find_active_by_teacher(
            &self,
            _teacher_id: Uuid,
        ) -> Result<Option<TelemetrySession>> {
            Ok(None)
        }
    }

    struct TimelineRepository {
        save_count: AtomicUsize,
        result: BatchSaveResult,
    }

    #[async_trait]
    impl TimelineEntryRepository for TimelineRepository {
        async fn save(&self, _entry: &TimelineEntry) -> Result<()> {
            Ok(())
        }

        async fn save_batch(
            &self,
            _batch_id: Uuid,
            _telemetry_session_id: Uuid,
            _payload_hash: &str,
            _entries: &[TimelineEntry],
        ) -> Result<BatchSaveResult> {
            self.save_count.fetch_add(1, Ordering::SeqCst);
            Ok(self.result)
        }
    }

    struct NoopEventBus;

    #[async_trait]
    impl EventBus for NoopEventBus {
        async fn publish(&self, _event: TelemetrySessionEvent) -> Result<()> {
            Ok(())
        }

        async fn publish_all(&self, _events: Vec<TelemetrySessionEvent>) -> Result<()> {
            Ok(())
        }
    }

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

    fn completed_session(teacher_id: Uuid) -> TelemetrySession {
        let timestamp = Utc.with_ymd_and_hms(2026, 9, 30, 12, 0, 0).unwrap();
        TelemetrySession::rehydrate(
            Uuid::new_v4(),
            teacher_id,
            Uuid::new_v4(),
            TelemetrySessionState::Completed,
            SessionSource::Browser,
            SessionContext {
                device_type: None,
                platform: None,
                connectivity: None,
                timezone: None,
                locale: None,
                modality: None,
                notes: None,
            },
            timestamp,
            Some(timestamp),
            0,
            2,
            timestamp,
            timestamp,
        )
    }

    fn command(session_id: Uuid, teacher_id: Uuid) -> EventsBatchTelemetrySessionCommand {
        EventsBatchTelemetrySessionCommand {
            batch_id: Uuid::new_v4(),
            session_id,
            teacher_id,
            events: vec![event("page_view")],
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

    #[tokio::test]
    async fn accepts_a_batch_for_a_completed_session() {
        let teacher_id = Uuid::new_v4();
        let session = completed_session(teacher_id);
        let timeline_repository = Arc::new(TimelineRepository {
            save_count: AtomicUsize::new(0),
            result: BatchSaveResult::Processed,
        });
        let handler = EventsBatchTelemetrySessionHandler::new(
            Arc::new(SessionRepository {
                session: session.clone(),
            }),
            timeline_repository.clone(),
            Arc::new(NoopEventBus),
        );

        let result = handler
            .handle(command(session.id, teacher_id))
            .await
            .unwrap();

        assert!(matches!(result.status, BatchProcessingStatus::Processed));
        assert_eq!(timeline_repository.save_count.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn rejects_a_batch_when_teacher_does_not_match_the_session() {
        let session = completed_session(Uuid::new_v4());
        let timeline_repository = Arc::new(TimelineRepository {
            save_count: AtomicUsize::new(0),
            result: BatchSaveResult::Processed,
        });
        let handler = EventsBatchTelemetrySessionHandler::new(
            Arc::new(SessionRepository {
                session: session.clone(),
            }),
            timeline_repository.clone(),
            Arc::new(NoopEventBus),
        );

        let error = match handler.handle(command(session.id, Uuid::new_v4())).await {
            Ok(_) => panic!("expected teacher/session mismatch"),
            Err(error) => error,
        };

        assert!(matches!(
            error.downcast_ref::<TelemetrySessionError>(),
            Some(TelemetrySessionError::TeacherSessionMismatch)
        ));
        assert_eq!(timeline_repository.save_count.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn returns_already_processed_when_retrying_after_session_completion() {
        let teacher_id = Uuid::new_v4();
        let session = completed_session(teacher_id);
        let timeline_repository = Arc::new(TimelineRepository {
            save_count: AtomicUsize::new(0),
            result: BatchSaveResult::AlreadyProcessed,
        });
        let handler = EventsBatchTelemetrySessionHandler::new(
            Arc::new(SessionRepository {
                session: session.clone(),
            }),
            timeline_repository.clone(),
            Arc::new(NoopEventBus),
        );

        let result = handler
            .handle(command(session.id, teacher_id))
            .await
            .unwrap();

        assert!(matches!(
            result.status,
            BatchProcessingStatus::AlreadyProcessed
        ));
        assert_eq!(timeline_repository.save_count.load(Ordering::SeqCst), 1);
    }
}
