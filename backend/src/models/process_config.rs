//! ProcessConfig entity — maps to the `process_config` table.
//!
//! Singleton table. The design-process section on the portfolio renders a
//! rotating cycle of phases (research → synthesis → prototype → ship…).
//! Phases are stored as a JSON array so the order can be rearranged in the
//! admin UI without a schema migration.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "process_config")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    /// JSON array of `{label, description, order}` objects
    pub phases: Json,
    pub visible: bool,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
