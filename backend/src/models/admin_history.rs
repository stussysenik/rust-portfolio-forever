//! AdminHistory entity — maps to the `admin_history` table.
//!
//! Append-only audit log. Every time an admin mutates a config value, we write
//! one row recording which table/field changed, the before and after values,
//! and a timestamp. This enables undo and forensic review without a separate
//! event-sourcing infrastructure.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "admin_history")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    /// The Postgres table name that was mutated. `table` is a reserved word
    /// so the underlying column is `table_name`; the Rust field remains
    /// ergonomically named.
    #[sea_orm(column_name = "table_name")]
    pub table: String,
    pub field: String,
    /// Previous value as JSON
    pub old_value: Json,
    /// New value as JSON
    pub new_value: Json,
    /// Unix epoch milliseconds — stored as bigint to match Convex semantics
    pub timestamp: i64,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
