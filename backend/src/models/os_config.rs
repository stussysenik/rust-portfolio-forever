//! OsConfig entity — maps to the `os_config` table.
//!
//! Singleton table. Powers the retro Win95 desktop simulation on the portfolio.
//! Icons and initial window positions are stored as JSON arrays; the frontend
//! renders them as draggable windows with pixel-art chrome.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "os_config")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    /// JSON array of `{label, icon, content?, action?, order}` desktop icons
    pub icons: Json,
    /// JSON array of `{title, content, x, y}` windows open on boot
    pub initial_windows: Json,
    pub desktop_color: Option<String>,
    pub visible: bool,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
