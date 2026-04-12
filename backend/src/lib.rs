//! Portfolio Backend - Loco.rs Implementation
//! 
//! A production-ready, WASM-first portfolio backend showcasing:
//! - Rust type safety and performance
//! - Real-time ML/CV integration
//! - GPU animation orchestration
//! - Enterprise security (SOC 2, RBAC)
//! - Accessibility-first design

#![allow(clippy::missing_errors_doc)]

pub mod app;
pub mod controllers;
pub mod models;
pub mod services;
pub mod workers;
pub mod views;
pub mod middleware;

use loco_rs::prelude::*;

/// Application state shared across all requests
#[derive(Clone)]
pub struct AppState {
    /// Database connection pool
    pub db: DatabaseConnection,
    /// Cache client
    pub cache: Cache,
    /// Configuration
    pub config: AppConfig,
}

/// Application configuration
#[derive(Clone, Debug)]
pub struct AppConfig {
    /// Animation engine configuration
    pub animation: AnimationConfig,
    /// Feature flags
    pub features: FeatureFlags,
    /// Security settings
    pub security: SecurityConfig,
}

/// Animation engine configuration
#[derive(Clone, Debug)]
pub struct AnimationConfig {
    pub default_engine: AnimationEngine,
    pub gpu_enabled: bool,
    pub respect_reduced_motion: bool,
    pub max_duration_ms: u32,
}

#[derive(Clone, Debug)]
pub enum AnimationEngine {
    AnimeJS,
    GSAP,
}

impl std::fmt::Display for AnimationEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AnimationEngine::AnimeJS => write!(f, "animejs"),
            AnimationEngine::GSAP => write!(f, "gsap"),
        }
    }
}

/// Feature flags
#[derive(Clone, Debug, Default)]
pub struct FeatureFlags {
    pub websockets: bool,
    pub graphql: bool,
    pub admin_api: bool,
    pub ml_inference: bool,
    pub gpu_rendering: bool,
}

/// Security configuration
#[derive(Clone, Debug)]
pub struct SecurityConfig {
    pub jwt_secret: String,
    pub token_expiration_hours: i64,
    pub bcrypt_cost: u32,
    pub require_mfa: bool,
}

/// Initialize the application
pub async fn create_app() -> Result<Router> {
    let config = load_config().await?;
    let db = establish_database_connection(&config.database.uri).await?;
    let cache = Cache::new(&config.cache).await?;
    
    let state = AppState {
        db,
        cache,
        config: AppConfig {
            animation: AnimationConfig {
                default_engine: AnimationEngine::AnimeJS,
                gpu_enabled: true,
                respect_reduced_motion: true,
                max_duration_ms: 1000,
            },
            features: FeatureFlags {
                websockets: true,
                graphql: true,
                admin_api: true,
                ml_inference: true,
                gpu_rendering: true,
            },
            security: SecurityConfig {
                jwt_secret: std::env::var("JWT_SECRET")
                    .unwrap_or_else(|_| "dev-secret".to_string()),
                token_expiration_hours: 24,
                bcrypt_cost: 12,
                require_mfa: false,
            },
        },
    };

    // Build router with all routes
    let app = Router::new()
        // Content API
        .route("/api/v1/content", get(controllers::content::list))
        .route("/api/v1/content", post(controllers::content::create))
        .route("/api/v1/content/:id", get(controllers::content::get))
        .route("/api/v1/content/:id", patch(controllers::content::update))
        .route("/api/v1/content/:id", delete(controllers::content::delete))
        
        // Sections API
        .route("/api/v1/sections", get(controllers::sections::list))
        .route("/api/v1/sections/reorder", post(controllers::sections::reorder))
        
        // Animation API
        .route("/api/v1/animation/engine", get(controllers::animation::get_engine))
        .route("/api/v1/animation/engine", post(controllers::animation::set_engine))
        .route("/api/v1/animation/shader", post(controllers::animation::compile_shader))
        
        // GitHub integration
        .route("/api/v1/github/projects", get(controllers::github::list_projects))
        .route("/api/v1/github/sync", post(controllers::github::sync))
        
        // Real-time ML/CV
        .route("/api/v1/realtime/infer", post(controllers::realtime::infer))
        
        // Admin API
        .route("/api/v1/admin/config", get(controllers::admin::get_config))
        .route("/api/v1/admin/config", patch(controllers::admin::update_config))
        
        // Health check
        .route("/health", get(health_check))
        
        // WebSocket for real-time updates
        .route("/ws", get(controllers::websocket::handler))
        
        .layer(middleware::cors::create())
        .layer(middleware::auth::create())
        .layer(middleware::logging::create())
        .layer(middleware::rate_limit::create())
        .with_state(state);

    Ok(app)
}

/// Health check endpoint
async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "version": env!("CARGO_PKG_VERSION"),
        "timestamp": chrono::Utc::now().to_rfc3339(),
    }))
}

/// Load configuration from files and environment
async fn load_config() -> Result<Config> {
    let config = Config::builder()
        .add_source(config::File::with_name("config/development"))
        .add_source(config::Environment::with_prefix("PORTFOLIO"))
        .build()?;
    
    Ok(config)
}

/// Establish database connection
async fn establish_database_connection(uri: &str) -> Result<DatabaseConnection> {
    use sea_orm::{ConnectOptions, Database};
    
    let mut opts = ConnectOptions::new(uri.to_owned());
    opts.max_connections(10)
        .min_connections(2)
        .connect_timeout(std::time::Duration::from_secs(8))
        .acquire_timeout(std::time::Duration::from_secs(8));
    
    let db = Database::connect(opts).await?;
    Ok(db)
}

/// Re-export commonly used types
pub use loco_rs::prelude::*;
pub use sea_orm::{DatabaseConnection, EntityTrait, QueryFilter, Set};
