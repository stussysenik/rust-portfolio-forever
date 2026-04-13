//! LabEntry entity — maps to the `lab_entries` table.
//!
//! Experimental interactive experiments showcased in the "Lab" section. Each
//! entry declares a memory budget and a list of required GPU / WebGL features
//! so the frontend can gracefully fall back to a static image on low-end
//! devices.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "lab_entries")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub title: String,
    pub slug: Option<String>,
    pub description: String,
    /// "stable" | "beta" | "experimental" | "archived"
    pub status: String,
    pub date: String,
    pub source_url: Option<String>,
    pub entry_point: Option<String>,
    pub fallback_image: Option<String>,
    /// JSON array of tag strings
    pub tags: Json,
    pub memory_budget: f64,
    /// JSON array of required feature strings
    pub required_features: Json,
    pub order: i32,
    pub visible: bool,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
