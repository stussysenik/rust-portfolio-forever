//! Development seed binary.
//!
//! Populates the minimum set of rows needed for the Leptos frontend's Phase 1
//! vertical slice (home page renders real data). Idempotent — safe to run
//! repeatedly; each insert is guarded by a "find by unique key → skip" check.
//!
//! Run with:
//!     cargo run --manifest-path backend/Cargo.toml --bin seed

use anyhow::Result;
use chrono::Utc;
use portfolio_backend::db;
use portfolio_backend::models::{blog_post, cv_profile, page, site_config};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use serde_json::json;
use uuid::Uuid;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().with_env_filter("info").init();

    let conn = db::connect().await?;
    tracing::info!("Connected to database, seeding baseline rows…");

    seed_site_config(&conn).await?;
    seed_pages(&conn).await?;
    seed_cv_profile(&conn).await?;
    seed_blog_posts(&conn).await?;

    tracing::info!("Seed complete.");
    Ok(())
}

async fn seed_site_config(conn: &sea_orm::DatabaseConnection) -> Result<()> {
    if site_config::Entity::find().one(conn).await?.is_some() {
        tracing::info!("site_config already present — skipping");
        return Ok(());
    }
    site_config::ActiveModel {
        id: Set(Uuid::new_v4()),
        mode: Set("one-page".to_string()),
        section_order: Set(json!([])),
        parallax_speed: Set(1.0),
        reader_mode_route: Set(None),
        footer_edition: Set(Some("Edition 01".to_string())),
        footer_year: Set(Some(2026)),
        nav_mode: Set(Some("auto".to_string())),
        hero_visual: Set(None),
    }
    .insert(conn)
    .await?;
    tracing::info!("site_config seeded");
    Ok(())
}

async fn seed_pages(conn: &sea_orm::DatabaseConnection) -> Result<()> {
    let rows = [
        ("home", "Home", "/", "Home", 0),
        ("blog", "Blog", "/blog", "Blog", 1),
        ("cv", "CV", "/cv", "CV", 2),
    ];
    for (page_id, label, route, nav_label, nav_order) in rows {
        let existing = page::Entity::find()
            .filter(page::Column::PageId.eq(page_id))
            .one(conn)
            .await?;
        if existing.is_some() {
            tracing::info!("page {page_id} already present — skipping");
            continue;
        }
        page::ActiveModel {
            id: Set(Uuid::new_v4()),
            page_id: Set(page_id.to_string()),
            label: Set(label.to_string()),
            route: Set(route.to_string()),
            nav_label: Set(Some(nav_label.to_string())),
            nav_order: Set(nav_order),
            nav_visible: Set(true),
            visible: Set(true),
            archived: Set(Some(false)),
            sections: Set(json!([])),
            theme_overrides: Set(Some(json!({}))),
            meta: Set(Some(json!({}))),
        }
        .insert(conn)
        .await?;
        tracing::info!("page {page_id} seeded");
    }
    Ok(())
}

async fn seed_cv_profile(conn: &sea_orm::DatabaseConnection) -> Result<()> {
    if cv_profile::Entity::find().one(conn).await?.is_some() {
        tracing::info!("cv_profile already present — skipping");
        return Ok(());
    }
    cv_profile::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set("Stüssy Senik".to_string()),
        job_title: Set("Creative Technologist".to_string()),
        summary: Set("Staff-level creative technologist building polyglot full-stack systems.".to_string()),
        url: Set("https://stussysenik.example".to_string()),
        same_as: Set(json!([])),
        knows_about: Set(json!([])),
        taglines: Set(None),
        short_bio: Set(Some("Design-engineer. Rust, TypeScript, Swift, shaders.".to_string())),
        location: Set(Some("Earth".to_string())),
        available: Set(Some(true)),
        email: Set(None),
        edition: Set(Some("Edition 01".to_string())),
        created_date: Set(Some(Utc::now().to_rfc3339())),
    }
    .insert(conn)
    .await?;
    tracing::info!("cv_profile seeded");
    Ok(())
}

async fn seed_blog_posts(conn: &sea_orm::DatabaseConnection) -> Result<()> {
    let now = Utc::now().to_rfc3339();
    let rows = [
        (
            "hello-world",
            "Hello, Rust world",
            "Bringing up the co-existing Rust stack alongside the SvelteKit source. \
             This post is served from Postgres via Axum, rendered by Leptos in WASM.",
            "First post on the new Rust stack.",
        ),
        (
            "second-post",
            "Verifying the vertical slice",
            "A second seeded row so the blog list has more than one entry. \
             Markdown rendering is a later concern — this is plain text for now.",
            "Two rows prove the list query actually queries.",
        ),
    ];
    for (slug, title, content, excerpt) in rows {
        let existing = blog_post::Entity::find()
            .filter(blog_post::Column::Slug.eq(slug))
            .one(conn)
            .await?;
        if existing.is_some() {
            tracing::info!("blog_post {slug} already present — skipping");
            continue;
        }
        blog_post::ActiveModel {
            id: Set(Uuid::new_v4()),
            title: Set(title.to_string()),
            slug: Set(slug.to_string()),
            content: Set(Some(content.to_string())),
            excerpt: Set(Some(excerpt.to_string())),
            tags: Set(Some(json!([]))),
            published_at: Set(Some(now.clone())),
            cover_image: Set(None),
            visible: Set(true),
        }
        .insert(conn)
        .await?;
        tracing::info!("blog_post {slug} seeded");
    }
    Ok(())
}
