//! BlogPost entity — maps to the `blog_posts` table.
//!
//! First-class blog posts (replaces the previous Sanity CMS integration).
//! `slug` is unique and used for direct `/blog/:slug` routing; body content is
//! stored as markdown in `content`.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "blog_posts")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub content: Option<String>,
    pub excerpt: Option<String>,
    /// Optional JSON array of tag strings
    pub tags: Option<Json>,
    pub published_at: Option<String>,
    pub cover_image: Option<String>,
    pub visible: bool,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
