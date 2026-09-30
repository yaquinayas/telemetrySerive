use anyhow::{anyhow, Result};
use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::telemetry_session::{
    events::TelemetrySessionEvent,
    repositories::timeline_entry_repository::{
        BatchPayloadConflict, BatchSaveResult, TimelineEntryRepository,
    },
};

use crate::domain::telemetry_session::entities::timeline_entry::TimelineEntry;
use crate::infrastructure::persistence::postgres::mappers::timeline_entry_mapper::TimelineEntryMapper;
use crate::infrastructure::persistence::postgres::models::timeline_entry_model::TimelineEntryModel;

pub struct PostgresTimelineEntryRepository {
    pool: PgPool,
}

impl PostgresTimelineEntryRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TimelineEntryRepository for PostgresTimelineEntryRepository {
    async fn save(&self, entry: &TimelineEntry) -> Result<()> {
        //imprimir lo que trae entry
        eprintln!("Saving timeline entry: {:?}", entry);

        //window_title, se quitó porque se decidió no usarlo, pero se dejó en la estructura por si se quiere agregar en el futuro, por ahora se guarda como null en la base de datos
        sqlx::query(
            r#"

            INSERT INTO telemetry_timeline_entries (

                id,

                telemetry_session_id,

                occurred_at,

                event_type,

                application_name,

                url,

                domain,

                metadata_json

            )

            VALUES (

                $1,$2,$3,$4,$5,$6,$7,COALESCE($8, '{}'::jsonb)

            )

            "#,
        )
        .bind(entry.id)
        .bind(entry.telemetry_session_id)
        .bind(entry.occurred_at)
        .bind(&entry.event_type)
        .bind(&entry.application_name)
        // .bind(&entry.window_title)
        .bind(&entry.url)
        .bind(&entry.domain)
        .bind(&entry.metadata_json)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn save_batch(
        &self,
        batch_id: Uuid,
        telemetry_session_id: Uuid,
        payload_hash: &str,
        entries: &[TimelineEntry],
    ) -> Result<BatchSaveResult> {
        let mut transaction = self.pool.begin().await?;

        let inserted = sqlx::query_scalar::<_, Uuid>(
            r#"
            INSERT INTO telemetry_event_batches (
                batch_id,
                telemetry_session_id,
                payload_hash
            )
            VALUES ($1, $2, $3)
            ON CONFLICT (batch_id) DO NOTHING
            RETURNING batch_id
            "#,
        )
        .bind(batch_id)
        .bind(telemetry_session_id)
        .bind(payload_hash)
        .fetch_optional(&mut *transaction)
        .await?;

        if inserted.is_none() {
            let existing = sqlx::query_as::<_, (Uuid, String)>(
                r#"
                SELECT telemetry_session_id, payload_hash
                FROM telemetry_event_batches
                WHERE batch_id = $1
                "#,
            )
            .bind(batch_id)
            .fetch_one(&mut *transaction)
            .await?;

            if existing.0 != telemetry_session_id || existing.1 != payload_hash {
                return Err(BatchPayloadConflict.into());
            }

            transaction.commit().await?;
            return Ok(BatchSaveResult::AlreadyProcessed);
        }

        for entry in entries {
            sqlx::query(
                r#"
                INSERT INTO telemetry_timeline_entries (
                    id,
                    telemetry_session_id,
                    occurred_at,
                    event_type,
                    application_name,
                    url,
                    domain,
                    metadata_json
                )
                VALUES ($1,$2,$3,$4,$5,$6,$7,COALESCE($8, '{}'::jsonb))
                "#,
            )
            .bind(entry.id)
            .bind(entry.telemetry_session_id)
            .bind(entry.occurred_at)
            .bind(&entry.event_type)
            .bind(&entry.application_name)
            .bind(&entry.url)
            .bind(&entry.domain)
            .bind(&entry.metadata_json)
            .execute(&mut *transaction)
            .await?;
        }

        transaction.commit().await?;
        Ok(BatchSaveResult::Processed)
    }
}
