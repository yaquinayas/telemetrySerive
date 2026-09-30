use std::sync::Arc;

use anyhow::Result;

use crate::application::{
    dto::admin_timeline_entry_dto::AdminTimelineEntryPageDto,
    ports::admin_telemetry_session_repository::AdminTelemetrySessionRepository,
};

use super::query::ListAdminTimelineEntriesQuery;

#[derive(Clone)]
pub struct ListAdminTimelineEntriesHandler {
    repository: Arc<dyn AdminTelemetrySessionRepository>,
}

impl ListAdminTimelineEntriesHandler {
    pub fn new(repository: Arc<dyn AdminTelemetrySessionRepository>) -> Self {
        Self { repository }
    }

    pub async fn handle(
        &self,
        query: ListAdminTimelineEntriesQuery,
    ) -> Result<Option<AdminTimelineEntryPageDto>> {
        let query = query.validate()?;
        if self
            .repository
            .find_by_id(query.session_id)
            .await?
            .is_none()
        {
            return Ok(None);
        }

        let filter = query.to_filter();
        let (items, total) = tokio::try_join!(
            self.repository.list_timeline(&filter),
            self.repository.count_timeline(&filter)
        )?;

        Ok(Some(AdminTimelineEntryPageDto {
            session_id: query.session_id,
            items,
            page: query.page,
            page_size: query.page_size,
            total,
        }))
    }
}
