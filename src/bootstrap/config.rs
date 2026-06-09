use config::{Config, File};
use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {

    pub server_port: u16,

    pub database_url: String,

    pub nats_url: String,

    pub log_level: String,
}

pub fn load_config() -> AppConfig {

    Config::builder()

        .add_source(
            File::with_name("config/local")
        )

        .build()
        .unwrap()

        .try_deserialize()
        .unwrap()
}