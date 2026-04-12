use loco_rs::prelude::*;
use crate::controllers::{ApiResponse, format_json};

pub fn routes() -> Routes {
    Routes::new().prefix("api/v1/sections")
        .add("/", get(list))
}

pub async fn list(_ctx: State<AppContext>) -> Result<Response> {
    format_json(ApiResponse::success(Vec::<String>::new()))
}
