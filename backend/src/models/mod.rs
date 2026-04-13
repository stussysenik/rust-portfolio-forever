//! SeaORM entity modules.
//!
//! Each sub-module contains a `Model` struct decorated with `DeriveEntityModel`
//! which tells SeaORM the table name and column types. The `portfolio-shared`
//! crate holds the *API* representation of these models; SeaORM entities are the
//! *persistence* layer and may diverge (e.g. JSON blobs, nullable vs optional).
//!
//! Every Convex table defined in `portfolio-forever/convex/schema.ts` has a
//! corresponding entity module here. The generic `content` table is an
//! additional heterogeneous-content bucket that pre-dates the one-to-one
//! Convex port and is kept for backwards compatibility.

pub mod academic_entry;
pub mod admin_history;
pub mod blog_post;
pub mod content;
pub mod cv_entry;
pub mod cv_language;
pub mod cv_profile;
pub mod cv_section;
pub mod display_config;
pub mod feature_flag;
pub mod gallery_item;
pub mod gifts_config;
pub mod github_project;
pub mod hero_case_study;
pub mod hero_config;
pub mod lab_entry;
pub mod likes_category;
pub mod minor_entry;
pub mod os_config;
pub mod page;
pub mod process_config;
pub mod section_registry;
pub mod site_config;
pub mod talks_entry;
pub mod terminal_config;
pub mod theme;
pub mod thumbnail_config;
pub mod works_entry;
