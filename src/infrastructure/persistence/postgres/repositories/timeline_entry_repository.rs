use async_trait::async_trait;
use uuid::Uuid;
use anyhow::{anyhow, Result};
use sqlx::{PgPool};


use crate::{
    domain::telemetry_session::{
        events::TelemetrySessionEvent,
        repositories::timeline_entry_repository::TimelineEntryRepository,
    },};

use crate::infrastructure::persistence::postgres::mappers::timeline_entry_mapper::TimelineEntryMapper;
use crate::infrastructure::persistence::postgres::models::timeline_entry_model::TimelineEntryModel;
use crate::domain::telemetry_session::entities::timeline_entry::TimelineEntry;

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
    
    async fn save(

        &self,

        entry: &TimelineEntry,

    ) -> Result<()> {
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

            "#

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
}
