use std::sync::Arc;

use anyhow::Result;

use crate::application::{
    dto::admin_telemetry_session_dto::AdminTelemetrySessionPageDto,
    ports::admin_telemetry_session_repository::AdminTelemetrySessionRepository,
};

use super::query::ListTelemetrySessionsQuery;

#[derive(Clone)]
pub struct ListTelemetrySessionsHandler {
    repository: Arc<dyn AdminTelemetrySessionRepository>,
}

impl ListTelemetrySessionsHandler {
    pub fn new(repository: Arc<dyn AdminTelemetrySessionRepository>) -> Self {
        Self { repository }
    }

    pub async fn handle(
        &self,
        query: ListTelemetrySessionsQuery,
    ) -> Result<AdminTelemetrySessionPageDto> {
        let query = query.validate()?;
        let filter = query.to_filter();
        let (items, total) = tokio::try_join!(
            self.repository.list(&filter),
            self.repository.count(&filter)
        )?;

        Ok(AdminTelemetrySessionPageDto {
            items,
            page: query.page,
            page_size: query.page_size,
            total,
        })
    }
}
