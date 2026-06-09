use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SessionSource {
    Mobile,
    Wearable,
    Browser,
    Desktop,
}

impl SessionSource {

    pub fn as_str(&self) -> &'static str {

        match self {

            Self::Mobile => "MOBILE",

            Self::Wearable => "WEARABLE",

            Self::Browser => "BROWSER",

            Self::Desktop => "DESKTOP",

        }

    }

    pub fn from_str(value: &str) -> Option<Self> {

        match value {

            "MOBILE" | "Mobile" => Some(Self::Mobile),

            "WEARABLE" | "Wearable" => Some(Self::Wearable),

            "BROWSER" | "Browser"    => Some(Self::Browser),

            "DESKTOP" | "Desktop" => Some(Self::Desktop),

            _ => None,

        }

    }

}