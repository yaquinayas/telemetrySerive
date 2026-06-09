
use async_trait::async_trait;
use anyhow::{anyhow, Result};

use crate::domain::telemetry_session::{
    aggregate::TelemetrySession,
    repository::TelemetrySessionRepository,
};

pub struct InMemoryTelemetrySessionRepository;

impl InMemoryTelemetrySessionRepository {

    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl TelemetrySessionRepository
    for InMemoryTelemetrySessionRepository
{

    async fn save(
        &self,
        session: &TelemetrySession,
    ) -> Result<()> {

        println!(
            "Session persisted: {:?}",
            session.id,
        );

        Ok(())
    }

    async fn update(
        &self,
        session: &TelemetrySession,
    ) -> Result<()> {

        println!(
            "Session updated: {:?}",
            session.id,
        );

        Ok(())
    }

    async fn find_by_id(
        &self,
        _id: uuid::Uuid,
    ) -> Result<Option<TelemetrySession>> {

        Ok(None)
    }

    async fn find_active_by_teacher(
        &self,
        _teacher_id: uuid::Uuid,
    ) -> Result<Option<TelemetrySession>> {

        Ok(None)
    }
}