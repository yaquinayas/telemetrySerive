use std::sync::Arc;

use anyhow::Result;

use crate::{
    application::{
        dto::telemetry_session_dto::TelemetrySessionDto,
        mappers::telemetry_session_mapper::TelemetrySessionMapper,
    },
    domain::telemetry_session::repository::TelemetrySessionRepository,
};

use super::query::GetTelemetrySessionQuery;

#[derive(Clone)]
pub struct GetTelemetrySessionHandler {

    repository: Arc<dyn TelemetrySessionRepository>,
}

impl GetTelemetrySessionHandler {

    pub fn new(
        repository: Arc<dyn TelemetrySessionRepository>,
    ) -> Self {

        Self {
            repository,
        }
    }
    pub async fn handle(
        &self,
        query: GetTelemetrySessionQuery,
    ) -> Result<TelemetrySessionDto> {

        let session =
            self.repository
                .find_by_id(query.session_id)
                .await?
                .ok_or_else(|| anyhow::anyhow!("session not found"))?;

        Ok(
            TelemetrySessionMapper::to_dto(&session)
        )
    }
}