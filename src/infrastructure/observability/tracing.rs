use tracing_subscriber::FmtSubscriber;

pub fn init_tracing() {

    let subscriber =
        FmtSubscriber::builder()
            .with_target(true)
            .finish();

    tracing::subscriber::set_global_default(subscriber)
        .expect("failed to initialize tracing");
}