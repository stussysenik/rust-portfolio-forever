use axum::middleware::Next;
use axum::response::Response;
use axum::http::Request;
use axum::body::Body;
use loco_rs::prelude::*;

pub async fn create(req: Request<Body>, next: Next) -> Result<Response> {
    Ok(next.run(req).await)
}
