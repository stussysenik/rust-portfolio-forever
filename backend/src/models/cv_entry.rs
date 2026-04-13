//! CvEntry entity — maps to the `cv_entries` table.
//!
//! Stores all CV items (work history, education, awards, publications, projects)
//! in a single discriminated table. The `entry_type` column acts as the
//! discriminator; the admin UI and frontend filter/group by it.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "cv_entries")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    /// "work" | "education" | "award" | "publication" | "project"
    pub entry_type: String,
    pub title: String,
    pub organization: Option<String>,
    pub location: Option<String>,
    pub start_date: String,
    pub end_date: Option<String>,
    pub description: Option<String>,
    /// JSON array of highlight strings
    pub highlights: Json,
    /// JSON array of tool/technology strings
    pub tools: Json,
    /// JSON array of collaborator name strings
    pub collaborators: Json,
    pub url: Option<String>,
    pub order: i32,
    pub visible: bool,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
