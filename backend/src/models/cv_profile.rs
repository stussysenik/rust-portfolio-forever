//! CvProfile entity — maps to the `cv_profile` table.
//!
//! Singleton profile document. Stores the author's name, job title, summary,
//! social links, and skill proficiencies that are rendered in the CV and the
//! structured JSON-LD markup used for SEO.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "cv_profile")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub name: String,
    pub job_title: String,
    pub summary: String,
    pub url: String,
    /// JSON array of profile URLs (Twitter, GitHub, …)
    pub same_as: Json,
    /// JSON array of `{name, proficiency}` objects
    pub knows_about: Json,
    /// Optional JSON array of `{lang, text}` localised taglines
    pub taglines: Option<Json>,
    pub short_bio: Option<String>,
    pub location: Option<String>,
    pub available: Option<bool>,
    pub email: Option<String>,
    pub edition: Option<String>,
    pub created_date: Option<String>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
