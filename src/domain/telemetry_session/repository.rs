use async_trait::async_trait;
use uuid::Uuid;
use anyhow::Result;

use super::aggregate::TelemetrySession;

#[async_trait]
pub trait TelemetrySessionRepository: Send + Sync {

    async fn save(
        &self,
        session: &TelemetrySession,
    ) -> Result<()>;
    

    async fn update(
        &self,
        session: &TelemetrySession,
    ) -> Result<()>;

    async fn find_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<TelemetrySession>>;

    async fn find_active_by_teacher(
        &self,
        teacher_id: Uuid,
    ) -> Result<Option<TelemetrySession>>;
}
