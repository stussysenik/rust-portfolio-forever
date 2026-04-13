//! MinorEntry entity — maps to the `minor_entries` table.
//!
//! Small "minor things" list entries (side notes, quick links, micro-works).
//! Grouped by free-form `category` and ordered within each category.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "minor_entries")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub category: String,
    pub text: String,
    pub year: Option<i32>,
    pub note: Option<String>,
    pub order: i32,
    pub visible: bool,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
