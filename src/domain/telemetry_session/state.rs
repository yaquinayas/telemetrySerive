use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TelemetrySessionState {
    Active,
    Completed,
    Crashed,
}

impl TelemetrySessionState {

    pub fn as_str(&self) -> &'static str {

        match self {

            Self::Active => "ACTIVE",

            Self::Completed => "COMPLETED",

            Self::Crashed => "CRASHED",


        }

    }

    pub fn from_str(value: &str) -> Option<Self> {

        match value {

            "Active" | "ACTIVE" => Some(Self::Active),

            "Completed" | "COMPLETED" => Some(Self::Completed),

            "Crashed" | "CRASHED"   => Some(Self::Crashed),


            _ => None,

        }

    }

}