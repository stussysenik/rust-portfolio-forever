use std::path::Path;
use async_trait::async_trait;
use loco_rs::{
    app::{AppContext, Hooks},
    boot::{BootResult, StartMode},
    controller::AppRoutes,
    db,
    environment::Environment,
    task::Tasks,
    Result,
    config::Config,
};
use migration::Migrator;

use crate::controllers;

pub struct App;

#[async_trait]
impl Hooks for App {
    fn app_name() -> &'static str {
        "portfolio"
    }

    fn app_version() -> String {
        env!("CARGO_PKG_VERSION").to_string()
    }

    async fn boot(_mode: StartMode, environment: &Environment, _config: Config) -> Result<BootResult> {
        db::boot_db::<Migrator>(StartMode::Server, environment).await
    }

    fn routes(_ctx: &AppContext) -> AppRoutes {
        AppRoutes::with_default_routes()
            .add_route(controllers::content::routes())
            .add_route(controllers::animation::routes())
            .add_route(controllers::admin::routes())
            .add_route(controllers::github::routes())
            .add_route(controllers::realtime::routes())
            .add_route(controllers::sections::routes())
            .add_route(controllers::websocket::routes())
    }

    fn register_tasks(_tasks: &mut Tasks) {}

    async fn truncate(_ctx: &AppContext) -> Result<()> {
        Ok(())
    }

    async fn seed(_ctx: &AppContext, _path: &Path) -> Result<()> {
        Ok(())
    }

    async fn connect_workers(_ctx: &AppContext, _queue: &loco_rs::prelude::Queue) -> Result<()> {
        Ok(())
    }
}
