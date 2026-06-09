use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::shared::domain::aggregate_root::AggregateRoot;

use super::{
    errors::TelemetrySessionError,
    events::TelemetrySessionEvent,
    state::TelemetrySessionState,
    value_objects::{
        session_context::SessionContext,
        session_source::SessionSource,
    },
};

#[derive(Debug, Clone)]
pub struct TelemetrySession {

    pub id: Uuid,

    pub teacher_id: Uuid,

    pub telemetry_definition_id: Uuid,

    pub state: TelemetrySessionState,

    pub source: SessionSource,

    pub context: SessionContext,

    pub started_at: DateTime<Utc>,

    pub ended_at: Option<DateTime<Utc>>,

    pub total_duration_seconds: i64,

    pub version: i64,

    pub created_at: DateTime<Utc>,

    pub updated_at: DateTime<Utc>,

    pending_events: Vec<TelemetrySessionEvent>,
}

impl TelemetrySession {

    pub fn rehydrate(
        id: Uuid,
        teacher_id: Uuid,
        telemetry_definition_id: Uuid,
        state: TelemetrySessionState,
        source: SessionSource,
        context: SessionContext,
        started_at: DateTime<Utc>,
        ended_at: Option<DateTime<Utc>>,
        total_duration_seconds: i64,
        version: i64,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Self {

        Self {
            id,
            teacher_id,
            telemetry_definition_id,
            state,
            source,
            context,
            started_at,
            ended_at,
            total_duration_seconds,
            version,
            created_at,
            updated_at,
            pending_events: vec![],
        }
    }

    pub fn start(
        teacher_id: Uuid,
        telemetry_definition_id: Uuid,
        source: SessionSource,
        context: SessionContext,
    ) -> Self {

        let now = Utc::now();

        let session_id = Uuid::new_v4();

        let mut session = Self {

            id: session_id,

            teacher_id,

            telemetry_definition_id,

            state: TelemetrySessionState::Active,

            source,

            context,

            started_at: now,

            ended_at: None,

            total_duration_seconds: 0,

            version: 1,

            created_at: now,

            updated_at: now,

            pending_events: vec![],
        };

        session.record_event(
            TelemetrySessionEvent::TelemetrySessionStarted {
                session_id,
                occurred_at: now,
            }
        );

        session
    }

    pub fn complete(
        &mut self,
    ) -> Result<(), TelemetrySessionError> {

        if self.state == TelemetrySessionState::Completed {
            return Err(
                TelemetrySessionError::SessionAlreadyCompleted
            );
        }

        let now = Utc::now();

        self.state = TelemetrySessionState::Completed;

        self.ended_at = Some(now);

        self.total_duration_seconds =
            now
                .signed_duration_since(self.started_at)
                .num_seconds();

        self.touch(now);

        self.record_event(
            TelemetrySessionEvent::TelemetrySessionCompleted {
                session_id: self.id,
                occurred_at: now,
            }
        );

        Ok(())
    }

    pub fn crash(
        &mut self,
    ) -> Result<(), TelemetrySessionError> {

        if self.state != TelemetrySessionState::Active {
            return Err(
                TelemetrySessionError::SessionNotActive
            );
        }

        let now = Utc::now();

        self.state = TelemetrySessionState::Crashed;

        self.ended_at = Some(now);

        self.total_duration_seconds =
            now
                .signed_duration_since(self.started_at)
                .num_seconds();

        self.touch(now);

      /*   self.record_event(
            TelemetrySessionEvent::TelemetrySessionCrashed {
                session_id: self.id,
                occurred_at: now,
            }
        ); */

        Ok(())
    }

    fn touch(
        &mut self,
        now: DateTime<Utc>,
    ) {
        self.updated_at = now;
        self.version += 1;
    }

    fn record_event(
        &mut self,
        event: TelemetrySessionEvent,
    ) {
        self.pending_events.push(event);
    }

    pub fn pull_events(
        &mut self,
    ) -> Vec<TelemetrySessionEvent> {
        std::mem::take(&mut self.pending_events)
    }
}

impl AggregateRoot for TelemetrySession {

    type Id = Uuid;

    fn id(&self) -> &Self::Id {
        &self.id
    }
}