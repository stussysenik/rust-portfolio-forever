//! Page entity — maps to the `pages` table.
//!
//! Composable pages in the page-first platform. Each page carries an ordered
//! list of section descriptors stored as JSON (because sections are
//! polymorphic and their `config` shape varies by `sectionType`). Nav metadata
//! controls how the page appears in the site navigation menu.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "pages")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub page_id: String,
    pub label: String,
    pub route: String,
    pub nav_label: Option<String>,
    pub nav_order: i32,
    pub nav_visible: bool,
    pub visible: bool,
    pub archived: Option<bool>,
    /// JSON array of section descriptor objects
    pub sections: Json,
    /// Optional arbitrary theme override payload
    pub theme_overrides: Option<Json>,
    /// Optional `{title?, description?, ogImage?}` meta object
    pub meta: Option<Json>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
