//! SiteConfig entity — maps to the `site_config` table.
//!
//! This is a singleton table (one row). The `mode` column controls whether the
//! portfolio renders as a one-page scroll, a multi-page app, a reader-friendly
//! view, or is disabled entirely.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "site_config")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    /// "one-page" | "multi-page" | "reader" | "disabled"
    pub mode: String,
    /// Ordered JSON array of section IDs
    pub section_order: Json,
    pub parallax_speed: f64,
    pub reader_mode_route: Option<String>,
    pub footer_edition: Option<String>,
    pub footer_year: Option<i32>,
    /// "auto" | "manual"
    pub nav_mode: Option<String>,
    pub hero_visual: Option<String>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
