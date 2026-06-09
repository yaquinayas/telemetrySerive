use chrono::{DateTime, Utc};
use uuid::Uuid;
use serde_json::Value;


use crate::{domain::telemetry_session::events::TelemetrySessionEvent, infrastructure::persistence::postgres::models::timeline_entry_model::TimelineEntryModel};

pub struct TimelineEntryMapper ;

impl TimelineEntryMapper {

    pub fn from_event(
        session_id: Uuid, 
        event: &TelemetrySessionEvent,
    ) -> TimelineEntryModel {

       match event {

        TelemetrySessionEvent::TelemetrySessionStarted { session_id, occurred_at 
        } => TimelineEntryModel {
                id: Uuid::new_v4(),
                telemetry_session_id: *session_id,
                event_type: "TelemetrySessionStarted".to_string(),
                occurred_at: *occurred_at,
                payload_json: Value::Null, // No additional details for this event
                created_at: Utc::now(),
        },
        
        TelemetrySessionEvent::TelemetrySessionPaused { session_id, occurred_at 
        
        } => TimelineEntryModel{
                id: Uuid::new_v4(),
                telemetry_session_id: *session_id,
                event_type: "TelemetrySessionPaused".to_string(),
                occurred_at: *occurred_at,
                payload_json: Value::Null, // No additional details for this event
                created_at: Utc::now(),
        },

        TelemetrySessionEvent::TelemetrySessionResumed { session_id, occurred_at 
        } => TimelineEntryModel{
                id: Uuid::new_v4(),
                telemetry_session_id: *session_id,
                event_type: "TelemetrySessionResumed".to_string(),
                occurred_at: *occurred_at,
                payload_json: Value::Null, // No additional details for this event
                created_at: Utc::now(),
        },
        TelemetrySessionEvent::TelemetrySessionCompleted { session_id, occurred_at } => TimelineEntryModel{
                id: Uuid::new_v4(),
                telemetry_session_id: *session_id,
                event_type: "TelemetrySessionCompleted".to_string(),
                occurred_at: *occurred_at,
                payload_json: Value::Null, // No additional details for this event
                created_at: Utc::now(),
        },

            _=> unimplemented!("Unsupported event type for mapping to TimelineEntryModel"),
             // Handle other event types here

       }
    }
    
}