use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Settings {

    pub database_url: String,

    pub nats_url: String,

    pub server_port: u16,
}