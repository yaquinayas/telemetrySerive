use chrono::{DateTime, Utc};

pub trait DomainEvent {
    fn event_name(&self) -> &'static str;
    fn occurred_at(&self) -> DateTime<Utc>;
}