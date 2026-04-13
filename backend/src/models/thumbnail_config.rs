//! ThumbnailConfig entity — maps to the `thumbnail_config` table.
//!
//! Per-section thumbnail display configuration (display mode, column count,
//! aspect ratio, hover preview toggle). Keyed by `section` string; enforced
//! unique per section at the database level.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "thumbnail_config")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    /// Section identifier e.g. "works" | "academia" | "likes"
    pub section: String,
    /// "grid" | "list" | "carousel" | "masonry"
    pub display_mode: String,
    pub columns: Option<i32>,
    pub show_preview: bool,
    pub preview_on_hover: bool,
    /// Free-form aspect string e.g. "16:9" | "4:3" | "1:1"
    pub aspect_ratio: Option<String>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
