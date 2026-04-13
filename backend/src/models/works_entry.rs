//! WorksEntry entity — maps to the `works_entries` table.
//!
//! Flagship portfolio projects. Each entry can include a live preview, video
//! preview, Mux playback id, focal crop coordinates, and a set of style
//! overrides (accent colour, badge style, impact metrics) stored as a nested
//! JSON object so the grid card can be customised per-entry.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "works_entries")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub title: String,
    pub url: String,
    pub category: Option<String>,
    pub preview: Option<String>,
    /// "live" | "static" | "video"
    pub preview_mode: Option<String>,
    pub video_preview: Option<String>,
    pub viewport: Option<i32>,
    pub cam: Option<String>,
    pub object_position: Option<String>,
    pub description: Option<String>,
    /// Optional JSON array of tool/technology strings
    pub tools: Option<Json>,
    pub year: Option<i32>,
    pub month: Option<i32>,
    pub featured: Option<String>,
    pub mux_playback_id: Option<String>,
    pub focal_x: Option<f64>,
    pub focal_y: Option<f64>,
    pub zoom: Option<f64>,
    pub order: i32,
    pub visible: bool,
    /// Optional nested `{accentColor?, badgeStyle?, impactMetrics?}` object
    pub style_overrides: Option<Json>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
