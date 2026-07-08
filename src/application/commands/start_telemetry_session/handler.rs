use std::sync::Arc;
use anyhow::{anyhow, Result};

use crate::{
    application::{
        dto::telemetry_session_dto::TelemetrySessionDto,
        mappers::telemetry_session_mapper::TelemetrySessionMapper,
        ports::event_bus::EventBus,
    },
    domain::telemetry_session::{
        aggregate::TelemetrySession,
        repository::TelemetrySessionRepository,
    },
};
use crate::domain::telemetry_session::repositories::timeline_entry_repository::TimelineEntryRepository;
use super::command::StartTelemetrySessionCommand;

#[derive(Clone)]
pub struct StartTelemetrySessionHandler {

    repository: Arc<dyn TelemetrySessionRepository>,

    timeline_repository: Arc<dyn TimelineEntryRepository>,

    event_bus: Arc<dyn EventBus>,
}

impl StartTelemetrySessionHandler {

    pub fn new(
        repository: Arc<dyn TelemetrySessionRepository>,
        timeline_repository: Arc<dyn TimelineEntryRepository>,
        event_bus: Arc<dyn EventBus>,
    ) -> Self {

        Self {
            repository,
            timeline_repository,
            event_bus,
        }
    }

    pub async fn handle(
        &self,
        command: StartTelemetrySessionCommand,
    ) -> Result<TelemetrySessionDto> {
        //las siguientes lineas permiten que se maneje una sesión
        //pero se deshabilitan para que exista una sesión activa por dispositivo
        //donde se haga login
        /*  
        if let Some(session) = self
            .repository
            .find_active_by_teacher(command.teacher_id)
            .await?
            
        {
            //ahora se retorna la sesión existente
            return Ok(
                TelemetrySessionMapper::to_dto(&session)
            )
        }*/

        let mut session =
            TelemetrySession::start(
                command.teacher_id,
                command.telemetry_definition_id,
                command.source,
                command.context,
            );

        self.repository
            .save(&session)
            .await?;

        let events = session.pull_events();

        self.event_bus
            .publish_all(events)
            .await?;

        Ok(
            TelemetrySessionMapper::to_dto(&session)
            )
    }
}