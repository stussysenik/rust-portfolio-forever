//! HeroCaseStudy entity — maps to the `hero_case_studies` table.
//!
//! Data-driven flagship shipments rendered in the hero section — each with a
//! problem / constraint / result narrative, optional role and framework, and
//! a time-to-ship label.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "hero_case_studies")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub title: String,
    pub role: Option<String>,
    pub time_to_ship: Option<String>,
    pub framework: Option<String>,
    pub problem: String,
    /// `constraint` is a Postgres reserved word, so the column is renamed to
    /// `constraint_text` while the Rust field stays ergonomic.
    #[sea_orm(column_name = "constraint_text")]
    pub constraint: String,
    pub result: String,
    pub order: i32,
    pub visible: bool,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
