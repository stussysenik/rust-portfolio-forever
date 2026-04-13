//! Request / Response DTOs for the Portfolio REST API.
//!
//! These types sit on top of the domain models in `models.rs`. Separating
//! "what lives in the database" from "what flows over the wire" keeps the
//! API surface stable even when internal representations change.
//!
//! Naming convention:
//! - `*Create`  — body for POST requests (required fields mirror Convex non-optional fields)
//! - `*Update`  — body for PATCH requests (every field optional for partial updates)
//! - `*Upsert`  — body for endpoints keyed on a natural key (key/section/etc.)
//! - `*Response`— what the server sends back (may flatten or enrich the model)
//! - `ListQuery`— shared pagination / filter query params
//!
//! All DTOs stay snake_case on the wire — matching the `models.rs` convention.

use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;

use crate::models::{
    AnimationBg, CvEntryType, DisplayViewMode, LabStatus, Link, NavMode, PageMeta, PageSection,
    PreviewMode, ProcessPhase, SiteMode, TalksEntryType, ThemeType, ThumbnailDisplayMode,
    WorksStyleOverrides,
};

// ---------------------------------------------------------------------------
// Shared pagination
// ---------------------------------------------------------------------------

/// Query parameters accepted by every list endpoint.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ListQuery {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
}

impl ListQuery {
    pub fn page(&self) -> u32 {
        self.page.unwrap_or(1).max(1)
    }
    pub fn per_page(&self) -> u32 {
        self.per_page.unwrap_or(20).clamp(1, 100)
    }
    pub fn offset(&self) -> u32 {
        (self.page() - 1) * self.per_page()
    }
}

/// Generic paginated response wrapper.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PagedResponse<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub page: u32,
    pub per_page: u32,
}

// ---------------------------------------------------------------------------
// Generic API envelope
// ---------------------------------------------------------------------------

/// Every response is wrapped in this envelope so clients have a predictable shape.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self { ok: true, data: Some(data), error: None }
    }
    pub fn err(msg: impl Into<String>) -> ApiResponse<()> {
        ApiResponse { ok: false, data: None, error: Some(msg.into()) }
    }
}

// ---------------------------------------------------------------------------
// Shared "reorder" DTO — used by every orderable resource
// ---------------------------------------------------------------------------

/// One entry in a reorder batch: pin a given record to a new `order` value.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReorderEntry {
    pub id: String,
    pub order: i32,
}

/// Body for `PATCH /{resource}/reorder` endpoints. Generic across every
/// orderable table so handlers can share a single decoder.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ReorderUpdates {
    pub updates: Vec<ReorderEntry>,
}

// ---------------------------------------------------------------------------
// SiteConfig DTOs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SiteConfigUpdate {
    pub mode: Option<SiteMode>,
    pub section_order: Option<Vec<String>>,
    pub parallax_speed: Option<f64>,
    pub reader_mode_route: Option<String>,
    pub footer_edition: Option<String>,
    pub footer_year: Option<i32>,
    pub nav_mode: Option<NavMode>,
    pub hero_visual: Option<String>,
}

// ---------------------------------------------------------------------------
// Theme DTOs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeCreate {
    pub theme_id: String,
    pub label: String,
    pub theme_type: ThemeType,
    pub colors: JsonValue,
    pub fonts: Option<JsonValue>,
    pub spacing: Option<JsonValue>,
    pub borders: Option<JsonValue>,
    pub is_built_in: bool,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ThemeUpdate {
    pub label: Option<String>,
    pub colors: Option<JsonValue>,
    pub fonts: Option<JsonValue>,
    pub spacing: Option<JsonValue>,
    pub borders: Option<JsonValue>,
    pub is_default: Option<bool>,
}

// ---------------------------------------------------------------------------
// CvEntry DTOs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CvEntryCreate {
    pub entry_type: CvEntryType,
    pub title: String,
    pub organization: Option<String>,
    pub location: Option<String>,
    pub start_date: String,
    pub end_date: Option<String>,
    pub description: Option<String>,
    pub highlights: Option<Vec<String>>,
    pub tools: Option<Vec<String>>,
    pub collaborators: Option<Vec<String>>,
    pub url: Option<String>,
    pub order: i32,
    pub visible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CvEntryUpdate {
    pub entry_type: Option<CvEntryType>,
    pub title: Option<String>,
    pub organization: Option<String>,
    pub location: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub description: Option<String>,
    pub highlights: Option<Vec<String>>,
    pub tools: Option<Vec<String>>,
    pub collaborators: Option<Vec<String>>,
    pub url: Option<String>,
    pub order: Option<i32>,
    pub visible: Option<bool>,
}

// ---------------------------------------------------------------------------
// CvLanguage DTOs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CvLanguageCreate {
    pub name: String,
    pub level: String,
    pub order: i32,
    pub visible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CvLanguageUpdate {
    pub name: Option<String>,
    pub level: Option<String>,
    pub order: Option<i32>,
    pub visible: Option<bool>,
}

// ---------------------------------------------------------------------------
// CvSection DTOs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CvSectionCreate {
    pub name: String,
    pub section_type: String,
    pub order: i32,
    pub visible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CvSectionUpdate {
    pub name: Option<String>,
    pub section_type: Option<String>,
    pub order: Option<i32>,
    pub visible: Option<bool>,
}

// ---------------------------------------------------------------------------
// HeroConfig DTOs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HeroConfigUpdate {
    pub show_velocity: Option<bool>,
    pub show_ascii_donut: Option<bool>,
    pub show_ascii_wave: Option<bool>,
    pub show_pixel_art: Option<bool>,
    pub layout: Option<String>,
    pub accent_color: Option<String>,
    pub hero_name_size: Option<f64>,
    pub hero_name_weight: Option<f64>,
    pub hero_name_letter_spacing: Option<f64>,
    pub hero_name_line_height: Option<f64>,
    pub hero_name_text_wrap: Option<String>,
}

// ---------------------------------------------------------------------------
// HeroCaseStudy DTOs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeroCaseStudyCreate {
    pub title: String,
    pub role: Option<String>,
    pub time_to_ship: Option<String>,
    pub framework: Option<String>,
    pub problem: String,
    pub constraint: String,
    pub result: String,
    pub order: i32,
    pub visible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HeroCaseStudyUpdate {
    pub title: Option<String>,
    pub role: Option<String>,
    pub time_to_ship: Option<String>,
    pub framework: Option<String>,
    pub problem: Option<String>,
    pub constraint: Option<String>,
    pub result: Option<String>,
    pub order: Option<i32>,
    pub visible: Option<bool>,
}

// ---------------------------------------------------------------------------
// TerminalConfig DTOs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TerminalConfigUpdate {
    pub fortunes: Option<Vec<String>>,
    pub ascii_logo: Option<String>,
    pub neofetch_fields: Option<Vec<crate::models::TerminalNeofetchField>>,
    pub whoami_output: Option<String>,
    pub project_urls: Option<Vec<crate::models::TerminalProjectUrl>>,
    pub skills: Option<Vec<crate::models::TerminalSkill>>,
    pub packages: Option<Vec<crate::models::TerminalPackage>>,
    pub visible: Option<bool>,
}

// ---------------------------------------------------------------------------
// ProcessConfig DTOs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProcessConfigUpdate {
    pub phases: Option<Vec<ProcessPhase>>,
    pub visible: Option<bool>,
}

// ---------------------------------------------------------------------------
// OsConfig DTOs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OsConfigUpdate {
    pub icons: Option<Vec<crate::models::OsIcon>>,
    pub initial_windows: Option<Vec<crate::models::OsWindow>>,
    pub desktop_color: Option<String>,
    pub visible: Option<bool>,
}

// ---------------------------------------------------------------------------
// WorksEntry DTOs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorksEntryCreate {
    pub title: String,
    pub url: String,
    pub category: Option<String>,
    pub preview: Option<String>,
    pub preview_mode: Option<PreviewMode>,
    pub video_preview: Option<String>,
    pub viewport: Option<i32>,
    pub cam: Option<String>,
    pub object_position: Option<String>,
    pub description: Option<String>,
    pub tools: Option<Vec<String>>,
    pub year: Option<i32>,
    pub month: Option<i32>,
    pub featured: Option<String>,
    pub mux_playback_id: Option<String>,
    pub focal_x: Option<f64>,
    pub focal_y: Option<f64>,
    pub zoom: Option<f64>,
    pub order: i32,
    pub visible: bool,
    pub style_overrides: Option<WorksStyleOverrides>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorksEntryUpdate {
    pub title: Option<String>,
    pub url: Option<String>,
    pub category: Option<String>,
    pub preview: Option<String>,
    pub preview_mode: Option<PreviewMode>,
    pub video_preview: Option<String>,
    pub viewport: Option<i32>,
    pub cam: Option<String>,
    pub object_position: Option<String>,
    pub description: Option<String>,
    pub tools: Option<Vec<String>>,
    pub year: Option<i32>,
    pub month: Option<i32>,
    pub featured: Option<String>,
    pub mux_playback_id: Option<String>,
    pub focal_x: Option<f64>,
    pub focal_y: Option<f64>,
    pub zoom: Option<f64>,
    pub order: Option<i32>,
    pub visible: Option<bool>,
    pub style_overrides: Option<WorksStyleOverrides>,
}

// ---------------------------------------------------------------------------
// TalksEntry DTOs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TalksEntryCreate {
    pub title: String,
    pub entry_type: TalksEntryType,
    pub year: i32,
    pub month: Option<i32>,
    pub description: Option<String>,
    pub links: Option<Vec<Link>>,
    pub featured: Option<String>,
    pub category: Option<String>,
    pub order: i32,
    pub visible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TalksEntryUpdate {
    pub title: Option<String>,
    pub entry_type: Option<TalksEntryType>,
    pub year: Option<i32>,
    pub month: Option<i32>,
    pub description: Option<String>,
    pub links: Option<Vec<Link>>,
    pub featured: Option<String>,
    pub category: Option<String>,
    pub order: Option<i32>,
    pub visible: Option<bool>,
}

// ---------------------------------------------------------------------------
// AcademicEntry DTOs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcademicEntryCreate {
    pub title: String,
    pub authors: String,
    pub venue: Option<String>,
    pub year: i32,
    pub description: Option<String>,
    pub thumbnail_url: Option<String>,
    pub paper_url: Option<String>,
    pub code_url: Option<String>,
    pub demo_url: Option<String>,
    pub mux_playback_id: Option<String>,
    pub order: i32,
    pub visible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AcademicEntryUpdate {
    pub title: Option<String>,
    pub authors: Option<String>,
    pub venue: Option<String>,
    pub year: Option<i32>,
    pub description: Option<String>,
    pub thumbnail_url: Option<String>,
    pub paper_url: Option<String>,
    pub code_url: Option<String>,
    pub demo_url: Option<String>,
    pub mux_playback_id: Option<String>,
    pub order: Option<i32>,
    pub visible: Option<bool>,
}

// ---------------------------------------------------------------------------
// LikesCategory DTOs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LikesCategoryCreate {
    pub title: String,
    pub items: Vec<String>,
    pub order: i32,
    pub visible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LikesCategoryUpdate {
    pub title: Option<String>,
    pub items: Option<Vec<String>>,
    pub order: Option<i32>,
    pub visible: Option<bool>,
}

// ---------------------------------------------------------------------------
// GalleryItem DTOs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GalleryItemCreate {
    pub title: String,
    pub thumbnail_url: Option<String>,
    pub full_url: Option<String>,
    pub category: Option<Vec<String>>,
    pub year: Option<i32>,
    pub description: Option<String>,
    pub mux_playback_id: Option<String>,
    pub order: i32,
    pub visible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GalleryItemUpdate {
    pub title: Option<String>,
    pub thumbnail_url: Option<String>,
    pub full_url: Option<String>,
    pub category: Option<Vec<String>>,
    pub year: Option<i32>,
    pub description: Option<String>,
    pub mux_playback_id: Option<String>,
    pub order: Option<i32>,
    pub visible: Option<bool>,
}

// ---------------------------------------------------------------------------
// LabEntry DTOs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabEntryCreate {
    pub title: String,
    pub slug: Option<String>,
    pub description: String,
    pub status: LabStatus,
    pub date: String,
    pub source_url: Option<String>,
    pub entry_point: Option<String>,
    pub fallback_image: Option<String>,
    pub tags: Vec<String>,
    pub memory_budget: i32,
    pub required_features: Vec<String>,
    pub order: i32,
    pub visible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LabEntryUpdate {
    pub title: Option<String>,
    pub slug: Option<String>,
    pub description: Option<String>,
    pub status: Option<LabStatus>,
    pub date: Option<String>,
    pub source_url: Option<String>,
    pub entry_point: Option<String>,
    pub fallback_image: Option<String>,
    pub tags: Option<Vec<String>>,
    pub memory_budget: Option<i32>,
    pub required_features: Option<Vec<String>>,
    pub order: Option<i32>,
    pub visible: Option<bool>,
}

// ---------------------------------------------------------------------------
// MinorEntry DTOs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinorEntryCreate {
    pub category: String,
    pub text: String,
    pub year: Option<i32>,
    pub note: Option<String>,
    pub order: i32,
    pub visible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MinorEntryUpdate {
    pub category: Option<String>,
    pub text: Option<String>,
    pub year: Option<i32>,
    pub note: Option<String>,
    pub order: Option<i32>,
    pub visible: Option<bool>,
}

// ---------------------------------------------------------------------------
// BlogPost DTOs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlogPostCreate {
    pub title: String,
    pub slug: String,
    pub content: Option<String>,
    pub excerpt: Option<String>,
    pub tags: Option<Vec<String>>,
    pub published_at: Option<String>,
    pub cover_image: Option<String>,
    pub visible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BlogPostUpdate {
    pub title: Option<String>,
    pub slug: Option<String>,
    pub content: Option<String>,
    pub excerpt: Option<String>,
    pub tags: Option<Vec<String>>,
    pub published_at: Option<String>,
    pub cover_image: Option<String>,
    pub visible: Option<bool>,
}

// ---------------------------------------------------------------------------
// Page DTOs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageCreate {
    pub page_id: String,
    pub label: String,
    pub route: String,
    pub nav_label: Option<String>,
    pub nav_order: i32,
    pub nav_visible: bool,
    pub visible: bool,
    pub archived: Option<bool>,
    pub sections: Vec<PageSection>,
    pub theme_overrides: Option<JsonValue>,
    pub meta: Option<PageMeta>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PageUpdate {
    pub page_id: Option<String>,
    pub label: Option<String>,
    pub route: Option<String>,
    pub nav_label: Option<String>,
    pub nav_order: Option<i32>,
    pub nav_visible: Option<bool>,
    pub visible: Option<bool>,
    pub archived: Option<bool>,
    pub sections: Option<Vec<PageSection>>,
    pub theme_overrides: Option<JsonValue>,
    pub meta: Option<PageMeta>,
}

// ---------------------------------------------------------------------------
// FeatureFlag DTOs — keyed upsert (no plain create/update)
// ---------------------------------------------------------------------------

/// Feature flags use key-based upsert because `key` is the natural identifier
/// (all mutations are idempotent by key).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureFlagUpsert {
    pub key: String,
    pub enabled: bool,
    pub category: String,
}

// ---------------------------------------------------------------------------
// GithubProject DTOs — upsert because repo_name is the natural key
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GithubProjectUpsert {
    pub repo_name: String,
    pub description: String,
    pub language: Option<String>,
    pub url: String,
    pub category: String,
    pub enabled: bool,
    pub featured: bool,
    pub order: i32,
    pub last_synced: i64,
}

// ---------------------------------------------------------------------------
// GiftsConfig DTOs (singleton)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GiftsConfigUpdate {
    pub title: Option<String>,
    pub manifesto: Option<String>,
    pub call_to_action: Option<String>,
    pub contact_email: Option<String>,
    pub visible: Option<bool>,
}

// ---------------------------------------------------------------------------
// ThumbnailConfig DTOs — section-keyed upsert
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThumbnailConfigUpsert {
    pub section: String,
    pub display_mode: ThumbnailDisplayMode,
    pub columns: Option<i32>,
    pub show_preview: bool,
    pub preview_on_hover: bool,
    pub aspect_ratio: Option<String>,
}

// ---------------------------------------------------------------------------
// DisplayConfig DTOs — section-keyed upsert
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayConfigUpsert {
    pub section: String,
    pub view_mode: DisplayViewMode,
    pub animation_bg: AnimationBg,
    pub animation_speed: f64,
    pub animation_opacity: f64,
    pub immune: bool,
}

// ---------------------------------------------------------------------------
// SectionRegistry DTOs — section_id-keyed upsert / partial update
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SectionRegistryUpdate {
    pub label: Option<String>,
    pub route: Option<String>,
    pub order: Option<i32>,
    pub visible: Option<bool>,
    pub admin_visible: Option<bool>,
    pub view_mode: Option<String>,
    pub animation_bg: Option<String>,
    pub animation_speed: Option<f64>,
    pub animation_opacity: Option<f64>,
    pub immune: Option<bool>,
    pub cell_span: Option<i32>,
    pub cell_aspect: Option<String>,
    pub preview_type: Option<String>,
    pub data_table: Option<String>,
    pub accent_color: Option<String>,
}

// ---------------------------------------------------------------------------
// Sections (content) DTOs
// ---------------------------------------------------------------------------

/// Generic content/section create DTO — used for works, academia, talks etc.
/// Resource-specific endpoints can add stricter validation on their side.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentCreate {
    pub section: String,
    pub title: String,
    pub description: Option<String>,
    pub content: Option<String>,
    pub order: i32,
    pub visible: bool,
    /// Arbitrary extra metadata as JSON blob
    pub metadata: Option<JsonValue>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContentUpdate {
    pub title: Option<String>,
    pub description: Option<String>,
    pub content: Option<String>,
    pub order: Option<i32>,
    pub visible: Option<bool>,
    pub metadata: Option<JsonValue>,
}

// ---------------------------------------------------------------------------
// AdminHistory — read-only, no create/update DTOs needed
// ---------------------------------------------------------------------------

/// Query parameters for the admin history log.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AdminHistoryQuery {
    pub table: Option<String>,
    pub field: Option<String>,
    pub page: Option<u32>,
    pub per_page: Option<u32>,
}
