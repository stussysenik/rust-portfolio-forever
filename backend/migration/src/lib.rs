//! SeaORM migration runner.
//!
//! Add new migration structs to the `migrations()` vector in chronological order.
//! SeaORM tracks which migrations have been applied via the `seaql_migrations`
//! table, so re-running `Migrator::up` is safe and idempotent.

pub use sea_orm_migration::prelude::*;

mod m20240101_000001_create_content_and_sections;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![Box::new(
            m20240101_000001_create_content_and_sections::Migration,
        )]
    }
}
