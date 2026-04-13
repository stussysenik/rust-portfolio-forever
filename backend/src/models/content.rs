//! Generic content entity — maps to the `content` table.
//!
//! This table stores heterogeneous content items (works, academic papers, talks…)
//! in a single table. The `section` column discriminates the type, making it
//! easy to add new sections without schema migrations.
//!
//! Complex nested data (media, metadata) is stored as JSONB and deserialised
//! on the Rust side — a pragmatic trade-off that avoids normalising 10+ tables.

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "content")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    /// Discriminator: "works" | "academia" | "talks" | "gallery" | …
    pub section: String,
    pub title: String,
    pub description: Option<String>,
    /// Long-form rich text / markdown body
    pub content: Option<String>,
    /// JSON array of MediaItem objects
    pub media: Json,
    /// JSON blob of extra metadata (tools, year, links…)
    pub metadata: Json,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub published: bool,
    pub order: i32,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
