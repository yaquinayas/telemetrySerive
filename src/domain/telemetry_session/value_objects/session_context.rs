use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionContext {
    pub device_type: Option<String>,
    pub platform: Option<String>,
    pub connectivity: Option<String>,
    pub timezone: Option<String>,
    pub locale: Option<String>,
    pub modality: Option<String>,
    pub notes: Option<String>,
}

impl SessionContext {

    pub fn as_str(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }

}