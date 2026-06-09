use axum::{
    http::{Request, HeaderValue},
    middleware::Next,
    response::Response,
};

use uuid::Uuid;

pub async fn correlation_id_middleware<B>(
    mut request: Request<B>,
    next: Next<B>,
) -> Response {

    let correlation_id =
        Uuid::new_v4().to_string();

    request.headers_mut().insert(
        "x-correlation-id",
        HeaderValue::from_str(&correlation_id)
            .unwrap(),
    );

    next.run(request).await
}