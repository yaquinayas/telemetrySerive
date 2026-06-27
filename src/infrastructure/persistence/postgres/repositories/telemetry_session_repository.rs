use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;
use anyhow::{anyhow, Result};

use crate::{
    domain::telemetry_session::{
        aggregate::TelemetrySession,
        repository::TelemetrySessionRepository,
    },
    
    infrastructure::persistence::postgres::models::telemetry_session_model::TelemetrySessionModel,
    infrastructure::persistence::postgres::mappers::telemetry_session_mapper::TelemetrySessionPersistenceMapper,
};
use crate::domain::telemetry_session::state::TelemetrySessionState;
use crate::domain::telemetry_session::value_objects::session_source::SessionSource;
pub struct PostgresTelemetrySessionRepository {

    pool: PgPool,
}

impl PostgresTelemetrySessionRepository {

    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TelemetrySessionRepository
    for PostgresTelemetrySessionRepository
{

    async fn save(
        &self,
        session: &TelemetrySession,
    ) -> Result<()> {

//imprimir en consola el session convertido a json
        println!("Saving session: Temp ");
        println!("Status: {}", session.state.as_str());
        let result = sqlx::query(
            r#"
            INSERT INTO telemetry_sessions (
                id,
                teacher_id,
                telemetry_definition_id,
                status,
                source,
                started_at,
                ended_at,
                total_duration_seconds,
                context_json,
                version,
                created_at,
                updated_at
            )
            VALUES (
                $1,$2,$3,
                $4::telemetry_session_status,
                $5::telemetry_source,$6,$7,$8,$9,$10,$11,$12
                
            )
            "#,
        )
        .bind(session.id)
        .bind(session.teacher_id)
        .bind(session.telemetry_definition_id)
        .bind(session.state.as_str())
        .bind(session.source.as_str())
        .bind(session.started_at)
        .bind(session.ended_at)
        .bind(session.total_duration_seconds)
        .bind(serde_json::to_value(&session.context).unwrap())
        .bind(session.version)
        .bind(session.created_at)
        .bind(session.updated_at)
        .execute(&self.pool)
        .await
        .map_err(|e| anyhow!(e.to_string()))?;
        println!("Session saved: {:?}", result);
        Ok(())
    }

    async fn update(
        &self,
        session: &TelemetrySession,
    ) -> Result<()> {
        
        // optimistic locking
        let previous_version = session.version - 1;

        let result = sqlx::query(
            r#"
            UPDATE telemetry_sessions
            SET
                status = $1::telemetry_session_status,
                ended_at = $2,
                total_duration_seconds = $3,
                context_json = $4,
                version = $5,
                updated_at = $6
            WHERE id = $7
              AND version = $8
            "#,
        )
        .bind(session.state.as_str())
        .bind(session.ended_at)
        .bind(session.total_duration_seconds)
        .bind(serde_json::to_value(&session.context)?)
        .bind(session.version)
        .bind(session.updated_at)
        .bind(session.id)
        .bind(previous_version)
        .execute(&self.pool)
        .await
        .map_err(|e| anyhow!(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(anyhow!("Concurrent conflict occurred"));
        }

        Ok(())
    }

    async fn find_by_id(
    &self,
    id: Uuid,
    ) -> Result<Option<TelemetrySession>> {
        
        let model = sqlx::query_as::<_, TelemetrySessionModel>(
            r#"
            SELECT 
            id,
            teacher_id,
            telemetry_definition_id,
            status::text as status,
            source::text as source,
            started_at,
            ended_at,
            total_duration_seconds,
            context_json,
            version,
            created_at,
            updated_at
            
            FROM telemetry_sessions
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        println!("Session model found: {:?}", model);
        let Some(model) = model else {
            return Ok(None);
        };

        let aggregate =
            TelemetrySessionPersistenceMapper::to_domain(model)
                .map_err(|e| anyhow!(e.to_string()))?;
        println!("Session aggregate mapped: {:?}", aggregate);
        Ok(Some(aggregate))
    }

    async fn find_active_by_teacher(
        &self,
        teacher_id: Uuid,
    ) -> Result<Option<TelemetrySession>> {

        let model = sqlx::query_as::<_, TelemetrySessionModel>(

            r#"

            SELECT 
                id,

                teacher_id,

                telemetry_definition_id,

                status::text as status,

                source::text as source,

                started_at,

                ended_at,

                total_duration_seconds,

                context_json,

                version,

                created_at,

                updated_at

            FROM telemetry_sessions

            WHERE teacher_id = $1

            AND status = 'ACTIVE'::telemetry_session_status  

            LIMIT 1

            "#,

        )
        .bind(teacher_id)

        .fetch_optional(&self.pool)

        .await?;

        let Some(model) = model else {

            return Ok(None);

        };

        let aggregate =

            TelemetrySessionPersistenceMapper::to_domain(model)

                .map_err(|e| anyhow!(e.to_string()))?;

        Ok(Some(aggregate))
    }
}