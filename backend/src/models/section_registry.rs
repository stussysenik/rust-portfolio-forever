//! SectionRegistry entity — maps to the `section_registry` table.
//!
//! Controls the bento-grid layout and navigation for each portfolio section.
//! Every section (works, academia, terminal, OS…) has a registry entry that
//! describes its visual configuration (cell span, animation, accent colour)
//! and its routing metadata.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "section_registry")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    /// Stable string identifier e.g. "works" or "terminal"
    pub section_id: String,
    pub label: String,
    pub route: String,
    pub order: i32,
    pub visible: bool,
    pub admin_visible: bool,
    pub view_mode: String,
    pub animation_bg: String,
    pub animation_speed: f64,
    pub animation_opacity: f64,
    /// When `true`, the section ignores global theme animation toggle
    pub immune: bool,
    /// Number of bento grid cells this section spans
    pub cell_span: i32,
    pub cell_aspect: String,
    pub preview_type: String,
    pub data_table: Option<String>,
    pub accent_color: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
