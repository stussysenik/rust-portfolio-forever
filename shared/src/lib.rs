//! Portfolio Shared Types
//!
//! This crate is the single source of truth for all domain types shared between
//! the Rust backend (Axum + SeaORM) and the Leptos frontend (WASM). Keeping types
//! here means both sides always agree on serialisation shapes without code duplication.

pub mod api;
pub mod models;

// Re-export the most commonly used types at the crate root for ergonomic imports
// e.g. `use portfolio_shared::SiteConfig;` or `use portfolio_shared::WorksEntryCreate;`
pub use api::*;
pub use models::*;
