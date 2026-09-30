use anyhow::Result;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::application::dto::admin_telemetry_session_dto::AdminTelemetrySessionDto;

#[derive(Debug, Clone)]
pub struct AdminTelemetrySessionFilter {
    pub teacher_id: Option<Uuid>,
    pub status: Option<String>,
    pub started_from: Option<DateTime<Utc>>,
    pub started_to: Option<DateTime<Utc>>,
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
}
