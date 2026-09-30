use anyhow::{bail, Result};
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::application::ports::admin_telemetry_session_repository::AdminTimelineEntryFilter;

#[derive(Debug, Clone)]
pub struct ListAdminTimelineEntriesQuery {
    pub session_id: Uuid,
    pub event_type: Option<String>,
    pub occurred_from: Option<DateTime<Utc>>,
    pub occurred_to: Option<DateTime<Utc>>,
    pub page: u32,
    pub page_size: u32,
}

impl ListAdminTimelineEntriesQuery {
    pub fn validate(self) -> Result<Self> {
        if self.page == 0 {
            bail!("page must be greater than zero");
        }
        if !(1..=100).contains(&self.page_size) {
            bail!("page_size must be between 1 and 100");
        }
        if let (Some(from), Some(to)) = (self.occurred_from, self.occurred_to) {
            if from > to {
                bail!("occurred_from must be before or equal to occurred_to");
            }
        }
        if self
            .event_type
            .as_ref()
            .is_some_and(|value| value.trim().is_empty())
        {
            bail!("event_type must not be empty");
        }
        Ok(self)
    }

    pub fn to_filter(&self) -> AdminTimelineEntryFilter {
        AdminTimelineEntryFilter {
            session_id: self.session_id,
            event_type: self.event_type.clone(),
            occurred_from: self.occurred_from,
            occurred_to: self.occurred_to,
            limit: i64::from(self.page_size),
            offset: i64::from(self.page - 1) * i64::from(self.page_size),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query() -> ListAdminTimelineEntriesQuery {
        ListAdminTimelineEntriesQuery {
            session_id: Uuid::new_v4(),
            event_type: None,
            occurred_from: None,
            occurred_to: None,
            page: 1,
            page_size: 50,
        }
    }

    #[test]
    fn calculates_timeline_offset() {
        let mut query = query();
        query.page = 3;
        assert_eq!(query.validate().unwrap().to_filter().offset, 100);
    }

    #[test]
    fn rejects_empty_event_type() {
        let mut query = query();
        query.event_type = Some("  ".to_string());
        assert!(query.validate().is_err());
    }

    #[test]
    fn rejects_invalid_page_size() {
        let mut query = query();
        query.page_size = 0;
        assert!(query.validate().is_err());
    }
}
