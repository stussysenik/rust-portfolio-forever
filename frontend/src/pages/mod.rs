//! Route page components — one module per URL path.
//!
//! Each module exports a single `#[component] pub fn <Name>() -> impl IntoView`
//! that renders a placeholder for the route.  Real content will replace these
//! stubs once the backend and shared-types crates are ready.

pub mod academia;
pub mod admin;
pub mod blog;
pub mod blog_post;
pub mod cv;
pub mod gallery;
pub mod gifts;
pub mod home;
pub mod labs;
pub mod likes;
pub mod minor;
pub mod not_found;
pub mod os;
pub mod process;
pub mod scratchpad;
pub mod talks;
pub mod terminal;
pub mod works;
