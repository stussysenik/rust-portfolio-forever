//! `/` — Home page wired to the Rust backend.
//!
//! Demonstrates the Phase 1 vertical slice: `create_resource` fires two
//! fetches at mount time (`/api/v1/site-config`, `/api/v1/pages/nav`),
//! `<Suspense>` renders a fallback until both resolve, then the page shows
//! real data sourced from Postgres via Axum.

use leptos::*;
use leptos_meta::Title;
use leptos_router::A;

use crate::api::{get_nav_pages, get_site_config, NavPage, SiteConfig};

#[component]
pub fn Home() -> impl IntoView {
    // `create_local_resource` (vs `create_resource`) skips the SSR
    // `Serializable` bound — our DTOs only derive `Deserialize`, and
    // this app is pure CSR so hydration serialisation is not needed.
    let data = create_local_resource(
        || (),
        |_| async move {
            let cfg = get_site_config().await.ok();
            let nav = get_nav_pages().await.unwrap_or_default();
            (cfg, nav)
        },
    );

    view! {
        <Title text="Home — Stüssy Senik"/>
        <section class="page page-home">
            <Suspense fallback=move || view! { <p class="loading">"Loading…"</p> }>
                {move || data.get().map(|(cfg, nav)| view! {
                    <HomeHeader cfg=cfg/>
                    <HomeNav nav=nav/>
                })}
            </Suspense>
        </section>
    }
}

#[component]
fn HomeHeader(cfg: Option<SiteConfig>) -> impl IntoView {
    let title = cfg
        .as_ref()
        .and_then(|c| c.footer_edition.clone())
        .unwrap_or_else(|| "Stüssy Senik".to_string());
    let mode = cfg.as_ref().map(|c| c.mode.clone()).unwrap_or_default();
    view! {
        <header class="home-header">
            <h1>{title}</h1>
            <p class="meta">"Mode: " {mode}</p>
        </header>
    }
}

#[component]
fn HomeNav(nav: Vec<NavPage>) -> impl IntoView {
    view! {
        <nav class="home-nav" aria-label="Site pages">
            <ul>
                {nav.into_iter().map(|p| {
                    let label = p.nav_label.clone().unwrap_or_else(|| p.label.clone());
                    let route = p.route.clone();
                    view! {
                        <li><A href=route>{label}</A></li>
                    }
                }).collect_view()}
            </ul>
        </nav>
    }
}
