//! Library target for `portfolio-backend`.
//!
//! Exposes the internal modules so that secondary binaries (e.g. `src/bin/seed.rs`)
//! can reuse the same database connection, SeaORM entities, and error types as
//! the primary server binary. Cargo auto-picks `src/lib.rs` as a lib target
//! alongside the existing `[[bin]]` without any Cargo.toml changes.

pub mod db;
pub mod error;
pub mod models;
pub mod routes;
