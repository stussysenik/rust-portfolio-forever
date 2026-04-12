use loco_rs::prelude::*;
use crate::controllers::{ApiResponse, format_json};

pub fn routes() -> Routes {
    Routes::new().prefix("api/v1/github")
        .add("/projects", get(list_projects))
}

pub async fn list_projects(_ctx: State<AppContext>) -> Result<Response> {
    format_json(ApiResponse::success(Vec::<String>::new()))
}
