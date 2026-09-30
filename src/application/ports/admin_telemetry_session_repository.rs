use anyhow::Result;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::application::dto::{
    admin_telemetry_session_dto::AdminTelemetrySessionDto,
    admin_timeline_entry_dto::AdminTimelineEntryDto,
};

#[derive(Debug, Clone)]
pub struct AdminTelemetrySessionFilter {
    pub teacher_id: Option<Uuid>,
    pub status: Option<String>,
    pub started_from: Option<DateTime<Utc>>,
    pub started_to: Option<DateTime<Utc>>,
    pub limit: i64,
    pub offset: i64,
}

#[derive(Debug, Clone)]
pub struct AdminTimelineEntryFilter {
    pub session_id: Uuid,
    pub event_type: Option<String>,
    pub occurred_from: Option<DateTime<Utc>>,
    pub occurred_to: Option<DateTime<Utc>>,
    pub limit: i64,
    pub offset: i64,
}

#[async_trait]
pub trait AdminTelemetrySessionRepository: Send + Sync {
    async fn list(
        &self,
        filter: &AdminTelemetrySessionFilter,
    ) -> Result<Vec<AdminTelemetrySessionDto>>;

    async fn count(&self, filter: &AdminTelemetrySessionFilter) -> Result<i64>;

    async fn find_by_id(&self, id: Uuid) -> Result<Option<AdminTelemetrySessionDto>>;

    async fn list_timeline(
        &self,
        filter: &AdminTimelineEntryFilter,
    ) -> Result<Vec<AdminTimelineEntryDto>>;

    async fn count_timeline(&self, filter: &AdminTimelineEntryFilter) -> Result<i64>;
}
