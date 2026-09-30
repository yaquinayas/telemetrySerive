use std::sync::Arc;

use anyhow::Result;

use crate::application::{
    dto::admin_telemetry_session_dto::AdminTelemetrySessionDto,
    ports::admin_telemetry_session_repository::AdminTelemetrySessionRepository,
};

use super::query::GetAdminTelemetrySessionQuery;

#[derive(Clone)]
pub struct GetAdminTelemetrySessionHandler {
    repository: Arc<dyn AdminTelemetrySessionRepository>,
}

impl GetAdminTelemetrySessionHandler {
    pub fn new(repository: Arc<dyn AdminTelemetrySessionRepository>) -> Self {
        Self { repository }
    }

    pub async fn handle(
        &self,
        query: GetAdminTelemetrySessionQuery,
    ) -> Result<Option<AdminTelemetrySessionDto>> {
        self.repository.find_by_id(query.session_id).await
    }
}
