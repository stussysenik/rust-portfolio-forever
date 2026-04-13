//! `portfolio-frontend` — Leptos WASM shell.
//!
//! Module layout:
//!   - `api`        — HTTP client for the Rust backend
//!   - `app`        — root `App` component + `Router` configuration
//!   - `pages`      — one module per route
//!   - `components` — shared layout primitives (nav, layout shell, switchers)

pub mod api;
pub mod app;
pub mod components;
pub mod pages;

pub use app::App;

use wasm_bindgen::prelude::*;

/// WASM entry point.  `trunk` calls this automatically when the WASM module loads.
///
/// Pattern: panic hook first (so any subsequent panic shows a useful JS stack
/// trace), then logger, then mount the Leptos `App` component to `<body>`.
#[wasm_bindgen(start)]
pub fn start() {
    // Forward Rust panics to `console.error` so they're visible in DevTools.
    console_error_panic_hook::set_once();

    // Bridge `log::info!` / `log::error!` to `console.log` / `console.error`.
    wasm_logger::init(wasm_logger::Config::default());

    // Mount the root Leptos component.  CSR mode renders directly into <body>.
    leptos::mount_to_body(App);
}
