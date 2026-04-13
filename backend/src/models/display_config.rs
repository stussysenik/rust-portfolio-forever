//! DisplayConfig entity — maps to the `display_config` table.
//!
//! Per-section view mode, background animation, and animation intensity.
//! `immune` opts a section out of global animation toggles. Keyed uniquely by
//! `section` string.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "display_config")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub section: String,
    /// "grid" | "case-study" | "minimal-list" | "pixel-universe"
    pub view_mode: String,
    /// "none" | "conway" | "kanagawa" | "balatro"
    pub animation_bg: String,
    pub animation_speed: f64,
    pub animation_opacity: f64,
    pub immune: bool,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
