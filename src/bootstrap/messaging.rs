use async_nats::Client;

use crate::bootstrap::config::AppConfig;

pub async fn init_nats(
    config: &AppConfig,
) -> Client {

    async_nats::connect(
        &config.nats_url
    )
    .await
    .expect("failed to connect nats")
}