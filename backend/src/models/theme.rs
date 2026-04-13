//! Theme entity — maps to the `themes` table.
//!
//! Each theme carries a full set of design tokens (colors, fonts, spacing, borders)
//! stored as JSONB. This avoids wide tables with hundreds of nullable columns and
//! lets the frontend apply tokens dynamically via CSS custom properties.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "themes")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    /// Stable string identifier e.g. "dark-forest"
    pub theme_id: String,
    pub label: String,
    /// "light" | "dark"
    pub theme_type: String,
    /// `{"background": "#fff", "foreground": "#000", ...}`
    pub colors: Json,
    pub fonts: Option<Json>,
    pub spacing: Option<Json>,
    pub borders: Option<Json>,
    pub is_built_in: bool,
    pub is_default: bool,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
