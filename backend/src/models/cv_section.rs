//! CvSection entity — maps to the `cv_sections` table.
//!
//! Editable list of CV section headings (Work, Education, Awards…) with
//! ordering and visibility controls so the admin can reshuffle the CV layout
//! without touching code.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "cv_sections")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub name: String,
    /// Free-form section type string (matches a `cv_entries.entry_type`)
    #[sea_orm(column_name = "entry_type")]
    pub entry_type: String,
    pub order: i32,
    pub visible: bool,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
