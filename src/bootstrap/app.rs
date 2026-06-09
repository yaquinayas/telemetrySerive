use std::sync::Arc;

use sqlx::PgPool;

use crate::{
    application::commands::start_telemetry_session::handler::StartTelemetrySessionHandler,
    infrastructure::{
        messaging::nats::event_bus::NatsEventBus,
        persistence::postgres::repositories::telemetry_session_repository::PostgresTelemetrySessionRepository,
    },
};

pub struct DependencyContainer {

    pub start_telemetry_session_handler:
        Arc<StartTelemetrySessionHandler>,
}

impl DependencyContainer {

    pub fn build(
        pool: PgPool,
    ) -> Self {

        let repository =
            Arc::new(
                PostgresTelemetrySessionRepository::new(pool)
            );

        let event_bus =
            Arc::new(
                NatsEventBus {}
            );

        let start_handler =
            Arc::new(
                StartTelemetrySessionHandler::new(
                    repository,
                    event_bus,
                )
            );

        Self {
            start_telemetry_session_handler:
                start_handler,
        }
    }
}