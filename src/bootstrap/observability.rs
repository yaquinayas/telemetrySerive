use tracing_subscriber::{
    layer::SubscriberExt,
    util::SubscriberInitExt,
};

pub fn init_observability() {

    tracing_subscriber::registry()

        .with(
            tracing_subscriber::EnvFilter::from_default_env()
        )

        .with(
            tracing_subscriber::fmt::layer()
        )

        .init();
}

init_tracing();
init_metrics();
init_telemetry();
init_propagation();