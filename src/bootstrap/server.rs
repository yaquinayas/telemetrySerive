use axum::Router;

pub async fn run_server(
    app: Router,
    port: u16,
) {

    let listener =
        tokio::net::TcpListener::bind(
            format!("0.0.0.0:{port}")
        )
        .await
        .unwrap();

    axum::serve(listener, app)

        .await

        .unwrap();
}