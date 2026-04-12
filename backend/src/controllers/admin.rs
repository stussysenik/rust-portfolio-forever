use loco_rs::prelude::*;
use crate::controllers::{ApiResponse, format_json};

pub fn routes() -> Routes {
    Routes::new().prefix("api/v1/admin")
        .add("/config", get(get_config))
}

pub async fn get_config(_ctx: State<AppContext>) -> Result<Response> {
    format_json(ApiResponse::success(serde_json::json!({ "config": "placeholder" })))
}
