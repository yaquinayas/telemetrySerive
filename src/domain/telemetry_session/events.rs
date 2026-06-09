use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::shared::domain::domain_event::DomainEvent;

#[derive(Debug, Clone)]
pub enum TelemetrySessionEvent {

    TelemetrySessionStarted {
        session_id: Uuid,
        occurred_at: DateTime<Utc>,
    },

    TelemetrySessionPaused {
        session_id: Uuid,
        occurred_at: DateTime<Utc>,
    },

    TelemetrySessionResumed {
        session_id: Uuid,
        occurred_at: DateTime<Utc>,
    },

    TelemetrySessionCompleted {
        session_id: Uuid,
        occurred_at: DateTime<Utc>,
    },

    FormResponseLinked {
        session_id: Uuid,
        response_id: Uuid,
        occurred_at: DateTime<Utc>,
    },
}

impl DomainEvent for TelemetrySessionEvent {

    fn event_name(&self) -> &'static str {
        match self {
            Self::TelemetrySessionStarted { .. } => "telemetry_session.started",
            Self::TelemetrySessionPaused { .. } => "telemetry_session.paused",
            Self::TelemetrySessionResumed { .. } => "telemetry_session.resumed",
            Self::TelemetrySessionCompleted { .. } => "telemetry_session.completed",
            Self::FormResponseLinked { .. } => "telemetry_session.response_linked",
        }
    }

    fn occurred_at(&self) -> DateTime<Utc> {
        match self {
            Self::TelemetrySessionStarted { occurred_at, .. } => *occurred_at,
            Self::TelemetrySessionPaused { occurred_at, .. } => *occurred_at,
            Self::TelemetrySessionResumed { occurred_at, .. } => *occurred_at,
            Self::TelemetrySessionCompleted { occurred_at, .. } => *occurred_at,
            Self::FormResponseLinked { occurred_at, .. } => *occurred_at,
        }
    }
}