//! Route modules — one module per API resource.
//!
//! Each module exposes a `router()` function that returns an [`axum::Router`]
//! scoped to its resource prefix. All routers are merged in `main.rs`.

pub mod academia;
pub mod admin_history;
pub mod blog;
pub mod content;
pub mod cv;
pub mod feature_flags;
pub mod gallery;
pub mod gifts;
pub mod github;
pub mod health;
pub mod hero;
pub mod labs;
pub mod likes;
pub mod minor;
pub mod os;
pub mod pages;
pub mod process;
pub mod sections;
pub mod site_config;
pub mod talks;
pub mod terminal;
pub mod themes;
pub mod works;
