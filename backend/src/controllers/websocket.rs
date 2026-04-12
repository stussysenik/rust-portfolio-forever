use loco_rs::prelude::*;

pub fn routes() -> Routes {
    Routes::new().add("/ws", get(handler))
}

pub async fn handler(_ctx: State<AppContext>) -> Result<Response> {
    Ok(().into_response())
}
