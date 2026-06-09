use std::fmt::Debug;

pub trait DomainEvent:
    Send + Sync + Debug
{
    fn event_type(&self) -> &'static str;
}