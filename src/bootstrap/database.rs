use sqlx::{
    postgres::PgPoolOptions,
    PgPool,
};

use crate::bootstrap::config::AppConfig;

pub async fn init_database(
    config: &AppConfig,
) -> PgPool {

    PgPoolOptions::new()

        .max_connections(20)

        .connect(&config.database_url)
        .await

        .expect("failed to connect database")
}

pub async fn run_migrations(
    pool: &PgPool,
) {

    sqlx::migrate!("./src/infrastructure/persistence/postgres/migrations")

        .run(pool)

        .await

        .expect("failed to run migrations");
}