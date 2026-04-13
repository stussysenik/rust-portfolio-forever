//! GithubProject entity — maps to the `github_projects` table.
//!
//! Cached metadata for GitHub repositories surfaced on the portfolio. A
//! background worker periodically fetches repo stats and upserts rows keyed
//! by `repo_name`; `last_synced` tracks the last successful refresh.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "github_projects")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub repo_name: String,
    pub description: String,
    pub language: Option<String>,
    pub url: String,
    pub category: String,
    pub enabled: bool,
    pub featured: bool,
    pub order: i32,
    /// Unix epoch milliseconds of last sync from the GitHub API
    pub last_synced: i64,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
