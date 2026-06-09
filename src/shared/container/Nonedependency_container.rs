use std::sync::Arc;

use sqlx::PgPool;

use crate::application::commands::start_telemetry_session::handler::StartTelemetrySessionHandler;

use crate::application::commands::pause_telemetry_session::handler::PauseTelemetrySessionHandler;

use crate::application::commands::resume_telemetry_session::handler::ResumeTelemetrySessionHandler;

use crate::application::commands::complete_telemetry_session::handler::CompleteTelemetrySessionHandler;

use crate::application::queries::get_telemetry_session::handler::GetTelemetrySessionHandler;

use crate::infrastructure::persistence::postgres::repositories::telemetry_session_repository::PostgresTelemetrySessionRepository;

pub struct DependencyContainer {

    pub start_telemetry_session_handler:
        Arc<StartTelemetrySessionHandler>,

    pub pause_telemetry_session_handler:
        Arc<PauseTelemetrySessionHandler>,

    pub resume_telemetry_session_handler:
        Arc<ResumeTelemetrySessionHandler>,

    pub complete_telemetry_session_handler:
        Arc<CompleteTelemetrySessionHandler>,

    pub get_telemetry_session_handler:
        Arc<GetTelemetrySessionHandler>,
}

impl DependencyContainer {

    pub fn build(pool: PgPool) -> Self {

        let repository =
            Arc::new(PostgresTelemetrySessionRepository::new(pool));

        Self {
            start_telemetry_session_handler:
                Arc::new(StartTelemetrySessionHandler::new(repository.clone())),

            pause_telemetry_session_handler:
                Arc::new(PauseTelemetrySessionHandler::new(repository.clone())),

            resume_telemetry_session_handler:
                Arc::new(ResumeTelemetrySessionHandler::new(repository.clone())),

            complete_telemetry_session_handler:
                Arc::new(CompleteTelemetrySessionHandler::new(repository.clone())),

            get_telemetry_session_handler:
                Arc::new(GetTelemetrySessionHandler::new(repository.clone())),
        }
    }
}