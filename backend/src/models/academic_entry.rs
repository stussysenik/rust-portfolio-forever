//! AcademicEntry entity — maps to the `academic_entries` table.
//!
//! Publications, research papers, and scholarly works shown on the academia
//! section. Each entry may carry a thumbnail, paper/code/demo URLs, and a Mux
//! playback id for hover preview video.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "academic_entries")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub title: String,
    pub authors: String,
    pub venue: Option<String>,
    pub year: i32,
    pub description: Option<String>,
    pub thumbnail_url: Option<String>,
    pub paper_url: Option<String>,
    pub code_url: Option<String>,
    pub demo_url: Option<String>,
    pub mux_playback_id: Option<String>,
    pub order: i32,
    pub visible: bool,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
