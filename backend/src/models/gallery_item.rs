//! GalleryItem entity — maps to the `gallery_items` table.
//!
//! Image / video gallery entries. Supports Mux playback ids for hover video
//! previews and a multi-category tag array for filtering.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "gallery_items")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub title: String,
    pub thumbnail_url: Option<String>,
    pub full_url: Option<String>,
    /// Optional JSON array of category strings
    pub category: Option<Json>,
    pub year: Option<i32>,
    pub description: Option<String>,
    pub mux_playback_id: Option<String>,
    pub order: i32,
    pub visible: bool,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
