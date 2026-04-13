//! Database connection helpers.
//!
//! SeaORM manages a connection pool internally. We create one pool at startup
//! and store it in [`AppState`], which Axum clones into every handler via
//! `State<AppState>` extractor.
//!
//! The pool is wrapped in `Option<Arc<DatabaseConnection>>` so the server can
//! start and serve the health endpoint even when no database is reachable —
//! handy for smoke-testing in CI pipelines that don't spin up Postgres.

use std::sync::Arc;

use sea_orm::{ConnectOptions, Database, DatabaseConnection};

/// Shared application state injected into Axum handlers via `State<AppState>`.
///
/// `Clone` is required by Axum — the clone is cheap because `Arc` is inside.
#[derive(Clone)]
pub struct AppState {
    /// `None` when no `DATABASE_URL` is configured.
    pub db: Option<Arc<DatabaseConnection>>,
}

/// Read `DATABASE_URL` from the environment and open a SeaORM connection pool.
///
/// Falls back to `postgres://postgres:postgres@localhost:5432/portfolio` when
/// the environment variable is absent so developers can start quickly without
/// any `.env` file.
///
/// Returns `Err` only if the connection string is present but the database is
/// unreachable, so callers should handle the error gracefully.
pub async fn connect() -> anyhow::Result<DatabaseConnection> {
    let url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/portfolio".to_string());

    let mut opts = ConnectOptions::new(url);
    opts.max_connections(10)
        .min_connections(1)
        .sqlx_logging(false); // flip to true for query-level debugging

    let db = Database::connect(opts).await?;
    Ok(db)
}
