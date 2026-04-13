//! Portfolio Backend — entry point
//!
//! # Architecture decision: plain Axum, not Loco.rs
//!
//! We use Axum directly rather than the Loco.rs framework because:
//! 1. Loco 0.16 changed internal APIs (`db::boot_db`, `StartMode`) that broke
//!    the existing scaffolding without a clear migration path.
//! 2. Plain Axum is simpler to reason about: router construction is explicit,
//!    no hidden convention-over-configuration magic.
//! 3. SeaORM works perfectly well outside Loco and we don't lose the ORM.
//!
//! If Loco stabilises and its ergonomics outweigh the overhead, it can be
//! layered on top of this foundation later.
//!
//! # Startup sequence
//! 1. Load `.env` (if present) so `DATABASE_URL` etc. are available.
//! 2. Initialise tracing / logging.
//! 3. Connect to Postgres via SeaORM (or skip if `DATABASE_URL` not set — useful
//!    for `cargo check` in CI without a running database).
//! 4. Run pending migrations.
//! 5. Build the Axum router, apply CORS + trace middleware.
//! 6. Bind to `0.0.0.0:3000` and serve.

use std::net::SocketAddr;

use axum::Router;
use migration::MigratorTrait;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

use portfolio_backend::{db, routes};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 1. Pull in .env so DATABASE_URL etc. are visible before anything reads them.
    dotenvy::dotenv().ok();

    // 2. Structured logging — respect RUST_LOG env var, default to info.
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Portfolio backend starting up");

    // 3. Database connection (optional at check time — see db.rs).
    //    We wrap in Option so the server starts even without a DB for smoke-testing.
    let db = db::connect().await.ok();
    if db.is_none() {
        tracing::warn!(
            "No database connection — all DB-backed endpoints will return 503. \
             Set DATABASE_URL to enable persistence."
        );
    }

    // 4. Run migrations if connected.
    if let Some(ref conn) = db {
        migration::Migrator::up(conn, None).await?;
        tracing::info!("Migrations applied");
    }

    // 5. Build the router.
    //    We pass the DB connection as shared state (wrapped in Arc inside AppState).
    let app = build_router(db);

    // 6. Bind and serve.
    let addr: SocketAddr = "0.0.0.0:3000".parse()?;
    tracing::info!("Listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

/// Assembles the full Axum [`Router`] with all middleware and route modules.
///
/// Extracted into its own function so integration tests can call it without
/// binding a TCP socket.
pub fn build_router(db: Option<sea_orm::DatabaseConnection>) -> Router {
    use db::AppState;
    use std::sync::Arc;

    let state = AppState { db: db.map(Arc::new) };

    Router::new()
        .merge(routes::health::router())
        .merge(routes::content::router())
        .merge(routes::sections::router())
        .merge(routes::hero::router())
        .merge(routes::site_config::router())
        .merge(routes::cv::router())
        .merge(routes::terminal::router())
        .merge(routes::process::router())
        .merge(routes::os::router())
        .merge(routes::themes::router())
        .merge(routes::works::router())
        .merge(routes::talks::router())
        .merge(routes::likes::router())
        .merge(routes::gallery::router())
        .merge(routes::gifts::router())
        .merge(routes::labs::router())
        .merge(routes::minor::router())
        .merge(routes::academia::router())
        .merge(routes::blog::router())
        .merge(routes::pages::router())
        .merge(routes::github::router())
        .merge(routes::feature_flags::router())
        .merge(routes::admin_history::router())
        // CORS: allow all origins in development. Tighten in production by
        // reading an allow-list from config/environment.
        .layer(
            CorsLayer::permissive(), // TODO: restrict origins for production
        )
        // Trace every request: method, URI, status, latency.
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
