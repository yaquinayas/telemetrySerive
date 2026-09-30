use std::sync::Arc;

use sqlx::PgPool;

use crate::{
    application::{
        commands::{
            complete_telemetry_session::handler::CompleteTelemetrySessionHandler,
            events_telemetry_session::handler::EventsTelemetrySessionHandler,
            events_batch_telemetry_session::handler::EventsBatchTelemetrySessionHandler,
            start_telemetry_session::handler::StartTelemetrySessionHandler,
        },
        queries::get_telemetry_session::handler::GetTelemetrySessionHandler,
        queries::get_admin_telemetry_session::handler::GetAdminTelemetrySessionHandler,
        queries::list_telemetry_sessions::handler::ListTelemetrySessionsHandler,
        queries::list_admin_timeline_entries::handler::ListAdminTimelineEntriesHandler,
    },
    infrastructure::{
        messaging::nats::event_bus::NatsEventBus,
        persistence::postgres::repositories::admin_telemetry_session_repository::PostgresAdminTelemetrySessionRepository,
        persistence::postgres::repositories::telemetry_session_repository::PostgresTelemetrySessionRepository,
        persistence::postgres::repositories::timeline_entry_repository::PostgresTimelineEntryRepository,
    },
};

use crate::domain::telemetry_session::repositories::timeline_entry_repository::TimelineEntryRepository;

pub struct DependencyContainer {

    pub start_telemetry_session_handler:
        Arc<StartTelemetrySessionHandler>,

    pub events_telemetry_session_handler:
        Arc<EventsTelemetrySessionHandler>,

    pub events_batch_telemetry_session_handler:
        Arc<EventsBatchTelemetrySessionHandler>,

    pub complete_telemetry_session_handler:
        Arc<CompleteTelemetrySessionHandler>,

    pub get_telemetry_session_handler:
        Arc<GetTelemetrySessionHandler>,
    pub list_telemetry_sessions_handler:
        Arc<ListTelemetrySessionsHandler>,
    pub get_admin_telemetry_session_handler:
        Arc<GetAdminTelemetrySessionHandler>,
    pub list_admin_timeline_entries_handler:
        Arc<ListAdminTimelineEntriesHandler>,
    pub timeline_repository:
        Arc<dyn TimelineEntryRepository>,
}

impl DependencyContainer {

    pub fn build(
        pool: PgPool,
    ) -> Self {

        let repository =
            Arc::new(
                PostgresTelemetrySessionRepository::new(pool.clone())
            );

        let admin_repository = Arc::new(
            PostgresAdminTelemetrySessionRepository::new(pool.clone())
        );

         let timeline_repository =
            Arc::new(
                PostgresTimelineEntryRepository::new(pool.clone())
            );

        let event_bus =
            Arc::new(
                NatsEventBus {}
            );

        let start_handler =
            Arc::new(
                StartTelemetrySessionHandler::new(
                    repository.clone(),
                    timeline_repository.clone(),
                    event_bus.clone(),
                )
            );

        let events_handler =
            Arc::new(
                EventsTelemetrySessionHandler::new(
                    repository.clone(),
                    timeline_repository.clone(),
                    event_bus.clone(),
                )
            );
        let events_batch_handler =
            Arc::new(
                EventsBatchTelemetrySessionHandler::new(
                    repository.clone(),
                    timeline_repository.clone(),
                    event_bus.clone(),
                )
            );

        let complete_handler =
            Arc::new(
                CompleteTelemetrySessionHandler::new(
                    repository.clone(),
                    timeline_repository.clone(),
                    event_bus.clone(),
                )
            );

        let get_handler =
            Arc::new(
                GetTelemetrySessionHandler::new(
                    repository,
                )
            );

        let list_telemetry_sessions_handler = Arc::new(
            ListTelemetrySessionsHandler::new(admin_repository.clone())
        );

        let get_admin_telemetry_session_handler = Arc::new(
            GetAdminTelemetrySessionHandler::new(admin_repository.clone())
        );

        let list_admin_timeline_entries_handler = Arc::new(
            ListAdminTimelineEntriesHandler::new(admin_repository)
        );

        

        Self {
            start_telemetry_session_handler:
                start_handler,

            events_telemetry_session_handler:
                events_handler,
            
            events_batch_telemetry_session_handler:
                events_batch_handler,

            complete_telemetry_session_handler:
                complete_handler,

            get_telemetry_session_handler:
                get_handler,
            list_telemetry_sessions_handler,
            get_admin_telemetry_session_handler,
            list_admin_timeline_entries_handler,
            timeline_repository:
                timeline_repository,
        }
    }
}
