use loco_rs::prelude::*;
use crate::controllers::{ApiResponse, format_json};

pub fn routes() -> Routes {
    Routes::new().prefix("api/v1/realtime")
        .add("/infer", post(infer))
}

pub async fn infer(_ctx: State<AppContext>) -> Result<Response> {
    format_json(ApiResponse::success(serde_json::json!({ "inference": "placeholder" })))
}
