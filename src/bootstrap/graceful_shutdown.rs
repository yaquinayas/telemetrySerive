pub async fn shutdown_signal() {

    tokio::signal::ctrl_c()

        .await

        .expect("failed shutdown signal");
}

axum::serve(listener, app)

    .with_graceful_shutdown(
        shutdown_signal()
    )

    .await

    .unwrap();