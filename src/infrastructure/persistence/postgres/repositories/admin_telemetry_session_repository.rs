use anyhow::Result;
use async_trait::async_trait;
use sqlx::{PgPool, Postgres, QueryBuilder};
use uuid::Uuid;

use crate::application::{
    dto::{
        admin_telemetry_session_dto::AdminTelemetrySessionDto,
        admin_timeline_entry_dto::AdminTimelineEntryDto,
    },
    ports::admin_telemetry_session_repository::{
        AdminTelemetrySessionFilter, AdminTelemetrySessionRepository, AdminTimelineEntryFilter,
    },
};

pub struct PostgresAdminTelemetrySessionRepository {
    pool: PgPool,
}

impl PostgresAdminTelemetrySessionRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn push_filters<'a>(
        builder: &mut QueryBuilder<'a, Postgres>,
        filter: &'a AdminTelemetrySessionFilter,
    ) {
        if let Some(teacher_id) = filter.teacher_id {
            builder.push(" AND ts.teacher_id = ").push_bind(teacher_id);
        }
        if let Some(status) = &filter.status {
            builder
                .push(" AND ts.status = ")
                .push_bind(status)
                .push("::telemetry_session_status");
        }
        if let Some(started_from) = filter.started_from {
            builder
                .push(" AND ts.started_at >= ")
                .push_bind(started_from);
        }
        if let Some(started_to) = filter.started_to {
            builder.push(" AND ts.started_at <= ").push_bind(started_to);
        }
    }

    fn push_timeline_filters<'a>(
        builder: &mut QueryBuilder<'a, Postgres>,
        filter: &'a AdminTimelineEntryFilter,
    ) {
        builder
            .push(" AND tte.telemetry_session_id = ")
            .push_bind(filter.session_id);
        if let Some(event_type) = &filter.event_type {
            builder.push(" AND tte.event_type = ").push_bind(event_type);
        }
        if let Some(occurred_from) = filter.occurred_from {
            builder
                .push(" AND tte.occurred_at >= ")
                .push_bind(occurred_from);
        }
        if let Some(occurred_to) = filter.occurred_to {
            builder
                .push(" AND tte.occurred_at <= ")
                .push_bind(occurred_to);
        }
    }
}

#[async_trait]
impl AdminTelemetrySessionRepository for PostgresAdminTelemetrySessionRepository {
    async fn list(
        &self,
        filter: &AdminTelemetrySessionFilter,
    ) -> Result<Vec<AdminTelemetrySessionDto>> {
        let mut builder = QueryBuilder::<Postgres>::new(
            r#"
            SELECT
                ts.id,
                ts.teacher_id,
                t.email AS teacher_email,
                ts.telemetry_definition_id,
                ts.status::text AS status,
                ts.source::text AS source,
                ts.started_at,
                ts.ended_at,
                ts.total_duration_seconds,
                ts.context_json,
                ts.version,
                ts.created_at,
                ts.updated_at
            FROM telemetry_sessions ts
            INNER JOIN teachers t ON t.id = ts.teacher_id
            WHERE TRUE
            "#,
        );
        Self::push_filters(&mut builder, filter);
        builder
            .push(" ORDER BY ts.started_at DESC, ts.id DESC LIMIT ")
            .push_bind(filter.limit)
            .push(" OFFSET ")
            .push_bind(filter.offset);

        Ok(builder
            .build_query_as::<AdminTelemetrySessionDto>()
            .fetch_all(&self.pool)
            .await?)
    }

    async fn count(&self, filter: &AdminTelemetrySessionFilter) -> Result<i64> {
        let mut builder = QueryBuilder::<Postgres>::new(
            r#"
            SELECT COUNT(*)
            FROM telemetry_sessions ts
            INNER JOIN teachers t ON t.id = ts.teacher_id
            WHERE TRUE
            "#,
        );
        Self::push_filters(&mut builder, filter);

        let (total,) = builder
            .build_query_as::<(i64,)>()
            .fetch_one(&self.pool)
            .await?;
        Ok(total)
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<AdminTelemetrySessionDto>> {
        Ok(sqlx::query_as::<_, AdminTelemetrySessionDto>(
            r#"
            SELECT
                ts.id,
                ts.teacher_id,
                t.email AS teacher_email,
                ts.telemetry_definition_id,
                ts.status::text AS status,
                ts.source::text AS source,
                ts.started_at,
                ts.ended_at,
                ts.total_duration_seconds,
                ts.context_json,
                ts.version,
                ts.created_at,
                ts.updated_at
            FROM telemetry_sessions ts
            INNER JOIN teachers t ON t.id = ts.teacher_id
            WHERE ts.id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?)
    }

    async fn list_timeline(
        &self,
        filter: &AdminTimelineEntryFilter,
    ) -> Result<Vec<AdminTimelineEntryDto>> {
        let mut builder = QueryBuilder::<Postgres>::new(
            r#"
            SELECT
                tte.id,
                tte.telemetry_session_id,
                tte.occurred_at,
                tte.event_type,
                tte.application_name,
                tte.url,
                tte.domain,
                tte.metadata_json,
                tte.created_at
            FROM telemetry_timeline_entries tte
            WHERE TRUE
            "#,
        );
        Self::push_timeline_filters(&mut builder, filter);
        builder
            .push(" ORDER BY tte.occurred_at DESC, tte.id DESC LIMIT ")
            .push_bind(filter.limit)
            .push(" OFFSET ")
            .push_bind(filter.offset);

        Ok(builder
            .build_query_as::<AdminTimelineEntryDto>()
            .fetch_all(&self.pool)
            .await?)
    }

    async fn count_timeline(&self, filter: &AdminTimelineEntryFilter) -> Result<i64> {
        let mut builder = QueryBuilder::<Postgres>::new(
            r#"
            SELECT COUNT(*)
            FROM telemetry_timeline_entries tte
            WHERE TRUE
            "#,
        );
        Self::push_timeline_filters(&mut builder, filter);

        let (total,) = builder
            .build_query_as::<(i64,)>()
            .fetch_one(&self.pool)
            .await?;
        Ok(total)
    }
}
