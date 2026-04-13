//! TerminalConfig entity — maps to the `terminal_config` table.
//!
//! Singleton table. The terminal widget on the portfolio site can display
//! `neofetch`-style system info, skill bars, fortune messages, and project
//! URLs — all configurable here without redeploying.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "terminal_config")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    /// Optional JSON array of fortune strings, shown randomly
    pub fortunes: Option<Json>,
    pub ascii_logo: Option<String>,
    /// Optional JSON array of `{label, value}` objects for neofetch display
    pub neofetch_fields: Option<Json>,
    pub whoami_output: Option<String>,
    /// Optional JSON array of `{name, url}` project links
    pub project_urls: Option<Json>,
    /// Optional JSON array of `{name, proficiency}` skill bars
    pub skills: Option<Json>,
    /// Optional JSON array of `{name, version, description}` packages
    pub packages: Option<Json>,
    pub visible: bool,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
