//! TalksEntry entity — maps to the `talks_entries` table.
//!
//! Public talks and interviews. `entry_type` discriminates between "talk" and
//! "interview"; nested `links` (label + url pairs) are stored as a JSON array.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "talks_entries")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub title: String,
    /// "talk" | "interview"
    #[sea_orm(column_name = "entry_type")]
    pub entry_type: String,
    pub year: i32,
    pub month: Option<i32>,
    pub description: Option<String>,
    /// Optional JSON array of `{label, url}` link objects
    pub links: Option<Json>,
    pub featured: Option<String>,
    pub category: Option<String>,
    pub order: i32,
    pub visible: bool,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
