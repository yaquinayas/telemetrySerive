use anyhow::{bail, Result};
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::application::ports::admin_telemetry_session_repository::AdminTelemetrySessionFilter;

#[derive(Debug, Clone)]
pub struct ListTelemetrySessionsQuery {
    pub teacher_id: Option<Uuid>,
    pub status: Option<String>,
    pub started_from: Option<DateTime<Utc>>,
    pub started_to: Option<DateTime<Utc>>,
    pub page: u32,
    pub page_size: u32,
}

impl ListTelemetrySessionsQuery {
    pub fn validate(self) -> Result<Self> {
        if self.page == 0 {
            bail!("page must be greater than zero");
        }
        if !(1..=100).contains(&self.page_size) {
            bail!("page_size must be between 1 and 100");
        }
        if let (Some(from), Some(to)) = (self.started_from, self.started_to) {
            if from > to {
                bail!("started_from must be before or equal to started_to");
            }
        }
        if let Some(status) = &self.status {
            if !matches!(status.as_str(), "ACTIVE" | "COMPLETED" | "CRASHED") {
                bail!("status must be ACTIVE, COMPLETED or CRASHED");
            }
        }
        Ok(self)
    }

    pub fn to_filter(&self) -> AdminTelemetrySessionFilter {
        AdminTelemetrySessionFilter {
            teacher_id: self.teacher_id,
            status: self.status.clone(),
            started_from: self.started_from,
            started_to: self.started_to,
            limit: i64::from(self.page_size),
            offset: i64::from(self.page - 1) * i64::from(self.page_size),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query() -> ListTelemetrySessionsQuery {
        ListTelemetrySessionsQuery {
            teacher_id: None,
            status: None,
            started_from: None,
            started_to: None,
            page: 1,
            page_size: 20,
        }
    }

    #[test]
    fn rejects_invalid_page_size() {
        let mut query = query();
        query.page_size = 101;
        assert!(query.validate().is_err());
    }

    #[test]
    fn rejects_unknown_status() {
        let mut query = query();
        query.status = Some("UNKNOWN".to_string());
        assert!(query.validate().is_err());
    }

    #[test]
    fn calculates_offset() {
        let mut query = query();
        query.page = 3;
        assert_eq!(query.validate().unwrap().to_filter().offset, 40);
    }
}
