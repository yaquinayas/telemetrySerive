mod application;
mod bootstrap;
mod domain;
mod infrastructure;
mod interfaces;
mod shared;

use bootstrap::{
    app::build_app,
    config::load_config,
    database::{
        init_database,
        run_migrations,
    },
    dependency_container::DependencyContainer,
    messaging::init_nats,
    observability::init_observability,
    server::run_server,
    graceful_shutdown::shutdown_signal,
};

#[tokio::main]
async fn main() {

    init_observability();

    let config =
        load_config();

    tracing::info!("starting telemetry tracking service");

    let db_pool =
        init_database(&config)
            .await;

    run_migrations(&db_pool)
        .await;

    let _nats =
        init_nats(&config)
            .await;

    let container =
        DependencyContainer::build(
            db_pool
        );

    let app =
        build_app(container);

    run_server(
        app,
        config.server_port,
    )
    .await;
}