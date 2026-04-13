//! Domain models mirroring the Convex schema.
//!
//! Each struct corresponds to one Convex table. The mapping strategy:
//! - Convex `v.string()` → Rust `String`
//! - Convex `v.optional(v.string())` → Rust `Option<String>`
//! - Convex `v.number()` → Rust `f64` (Convex numbers are IEEE-754 doubles) or `i32` for clear integers
//! - Convex `v.boolean()` → Rust `bool`
//! - Convex `v.array(...)` → Rust `Vec<...>`
//! - Convex `v.optional(v.array(...))` → Rust `Vec<...>` with `#[serde(default)]`
//! - Convex `v.any()` → Rust `serde_json::Value` (schema-less JSON blob)
//! - Convex `v.union(v.literal("a"), v.literal("b"))` → Rust enum with serde rename
//! - Convex document `_id` → Rust `String` (Convex IDs are opaque strings; Postgres uses uuid)
//!
//! Rust reserved keywords (`type`) are renamed to a semantic equivalent
//! (`entry_type`, `section_type`, etc.) and stay snake_case on the wire.
//!
//! All structs derive `Debug`, `Clone`, `Serialize`, `Deserialize` so they can be
//! used directly as Axum JSON payloads and SeaORM column values.

use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;

// ---------------------------------------------------------------------------
// Shared primitives
// ---------------------------------------------------------------------------

/// A hyperlink with a display label. Used by `talksEntries.links` and other
/// "label + url" tuples throughout the schema.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Link {
    pub label: String,
    pub url: String,
}

/// A single `{ label, value }` impact metric pill rendered on work cards.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImpactMetric {
    pub label: String,
    pub value: String,
}

// ---------------------------------------------------------------------------
// 1. cvEntries — work/education/award/publication/project history
// ---------------------------------------------------------------------------

/// The kind of CV entry.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CvEntryType {
    Work,
    Education,
    Award,
    Publication,
    Project,
}

/// One line on the CV.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CvEntry {
    /// Surrogate key (UUID in Postgres, Convex _id in source).
    pub id: String,
    pub entry_type: CvEntryType,
    pub title: String,
    pub organization: Option<String>,
    pub location: Option<String>,
    /// ISO-8601 date string e.g. "2023-06"
    pub start_date: String,
    pub end_date: Option<String>,
    pub description: Option<String>,
    #[serde(default)]
    pub highlights: Vec<String>,
    #[serde(default)]
    pub tools: Vec<String>,
    #[serde(default)]
    pub collaborators: Vec<String>,
    pub url: Option<String>,
    pub order: i32,
    pub visible: bool,
}

// ---------------------------------------------------------------------------
// 2. cvLanguages — spoken / written languages on the CV
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CvLanguage {
    pub id: String,
    pub name: String,
    pub level: String,
    pub order: i32,
    pub visible: bool,
}

// ---------------------------------------------------------------------------
// 3. cvProfile — the singleton profile document (name, bio, taglines…)
// ---------------------------------------------------------------------------

/// A skill with a 0-100 proficiency rating.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowsAboutEntry {
    pub name: String,
    pub proficiency: f64,
}

/// A translated tagline.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tagline {
    pub lang: String,
    pub text: String,
}

/// Singleton profile document — there should be exactly one row.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CvProfile {
    pub id: String,
    pub name: String,
    pub job_title: String,
    pub summary: String,
    pub url: String,
    /// `sameAs` links (LinkedIn, GitHub, etc.)
    pub same_as: Vec<String>,
    /// Technical skills with proficiency
    pub knows_about: Vec<KnowsAboutEntry>,
    #[serde(default)]
    pub taglines: Vec<Tagline>,
    pub short_bio: Option<String>,
    pub location: Option<String>,
    pub available: Option<bool>,
    pub email: Option<String>,
    pub edition: Option<String>,
    pub created_date: Option<String>,
}

// ---------------------------------------------------------------------------
// 4. cvSections — registry of CV sections (name + type + ordering)
// ---------------------------------------------------------------------------

/// A pluggable CV section. `section_type` is free-form (e.g. "skills",
/// "education", "awards") rather than a closed enum to stay forward-compatible
/// with the Convex source (which uses `v.string()` here).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CvSection {
    pub id: String,
    pub name: String,
    /// Original Convex field is `type`; renamed to avoid Rust keyword clash.
    pub section_type: String,
    pub order: i32,
    pub visible: bool,
}

// ---------------------------------------------------------------------------
// 5. siteConfig — global site presentation settings
// ---------------------------------------------------------------------------

/// Top-level display mode.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum SiteMode {
    OnePage,
    MultiPage,
    Reader,
    Disabled,
}

/// Navigation control mode.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum NavMode {
    Auto,
    Manual,
}

/// Singleton site configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SiteConfig {
    pub id: String,
    pub mode: SiteMode,
    /// Ordered list of section IDs for the main page
    pub section_order: Vec<String>,
    pub parallax_speed: f64,
    pub reader_mode_route: Option<String>,
    pub footer_edition: Option<String>,
    pub footer_year: Option<i32>,
    pub nav_mode: Option<NavMode>,
    pub hero_visual: Option<String>,
}

// ---------------------------------------------------------------------------
// 6. themes — layered design-token theme system
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ThemeType {
    Light,
    Dark,
}

/// A complete theme definition. Colors/fonts/spacing/borders are stored as
/// schema-less JSON blobs because their shape varies per theme.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub id: String,
    pub theme_id: String,
    pub label: String,
    pub theme_type: ThemeType,
    /// Design token map e.g. `{"background": "#fff", "foreground": "#000"}`
    pub colors: JsonValue,
    pub fonts: Option<JsonValue>,
    pub spacing: Option<JsonValue>,
    pub borders: Option<JsonValue>,
    pub is_built_in: bool,
    pub is_default: bool,
}

// ---------------------------------------------------------------------------
// 7. heroConfig — hero section display configuration (singleton)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeroConfig {
    pub id: String,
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
// 8. heroCaseStudies — data-driven flagship shipment cards in the hero
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeroCaseStudy {
    pub id: String,
    pub title: String,
    pub role: Option<String>,
    pub time_to_ship: Option<String>,
    pub framework: Option<String>,
    /// The problem statement (1-2 sentences)
    pub problem: String,
    /// Key constraint that shaped the solution
    pub constraint: String,
    /// Outcome / result
    pub result: String,
    pub order: i32,
    pub visible: bool,
}

// ---------------------------------------------------------------------------
// 9. terminalConfig — configurable data for the portfolio terminal widget
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalNeofetchField {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalProjectUrl {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalSkill {
    pub name: String,
    pub proficiency: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalPackage {
    pub name: String,
    pub version: String,
    pub description: String,
}

/// Terminal widget configuration (singleton).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalConfig {
    pub id: String,
    #[serde(default)]
    pub fortunes: Vec<String>,
    pub ascii_logo: Option<String>,
    #[serde(default)]
    pub neofetch_fields: Vec<TerminalNeofetchField>,
    pub whoami_output: Option<String>,
    #[serde(default)]
    pub project_urls: Vec<TerminalProjectUrl>,
    #[serde(default)]
    pub skills: Vec<TerminalSkill>,
    #[serde(default)]
    pub packages: Vec<TerminalPackage>,
    pub visible: bool,
}

// ---------------------------------------------------------------------------
// 10. processConfig — design-process cycle phases (singleton)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessPhase {
    pub label: String,
    pub description: Option<String>,
    pub order: i32,
}

/// Singleton process configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessConfig {
    pub id: String,
    pub phases: Vec<ProcessPhase>,
    pub visible: bool,
}

// ---------------------------------------------------------------------------
// 11. osConfig — Win95-style desktop simulation (singleton)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OsIcon {
    pub label: String,
    pub icon: String,
    pub content: Option<String>,
    pub action: Option<String>,
    pub order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OsWindow {
    pub title: String,
    pub content: String,
    pub x: f64,
    pub y: f64,
}

/// OS desktop configuration (singleton).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OsConfig {
    pub id: String,
    pub icons: Vec<OsIcon>,
    pub initial_windows: Vec<OsWindow>,
    pub desktop_color: Option<String>,
    pub visible: bool,
}

// ---------------------------------------------------------------------------
// 12. adminHistory — audit log of config mutations
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminHistoryEntry {
    pub id: String,
    /// Which table was mutated
    pub table: String,
    /// Which field was mutated
    pub field: String,
    /// Previous value (arbitrary JSON)
    pub old_value: JsonValue,
    /// New value (arbitrary JSON)
    pub new_value: JsonValue,
    /// Unix epoch milliseconds
    pub timestamp: i64,
}

// ---------------------------------------------------------------------------
// 13. sectionRegistry — bento grid layout + navigation registry
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SectionRegistryEntry {
    pub id: String,
    pub section_id: String,
    pub label: String,
    pub route: String,
    pub order: i32,
    pub visible: bool,
    pub admin_visible: bool,
    pub view_mode: String,
    pub animation_bg: String,
    pub animation_speed: f64,
    pub animation_opacity: f64,
    pub immune: bool,
    pub cell_span: i32,
    pub cell_aspect: String,
    pub preview_type: String,
    pub data_table: Option<String>,
    pub accent_color: String,
}

// ---------------------------------------------------------------------------
// 14. academicEntries — papers / talks / publications
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcademicEntry {
    pub id: String,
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

// ---------------------------------------------------------------------------
// 15. worksEntries — selected work / case study cards
// ---------------------------------------------------------------------------

/// How a work's preview is rendered on the grid.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PreviewMode {
    Live,
    Static,
    Video,
}

/// Optional per-work visual overrides — accent color, badge style, impact
/// metrics rendered on the card.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorksStyleOverrides {
    pub accent_color: Option<String>,
    pub badge_style: Option<String>,
    #[serde(default)]
    pub impact_metrics: Vec<ImpactMetric>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorksEntry {
    pub id: String,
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
    #[serde(default)]
    pub tools: Vec<String>,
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

// ---------------------------------------------------------------------------
// 16. talksEntries — talks & interviews
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TalksEntryType {
    Talk,
    Interview,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TalksEntry {
    pub id: String,
    pub title: String,
    pub entry_type: TalksEntryType,
    pub year: i32,
    pub month: Option<i32>,
    pub description: Option<String>,
    #[serde(default)]
    pub links: Vec<Link>,
    pub featured: Option<String>,
    pub category: Option<String>,
    pub order: i32,
    pub visible: bool,
}

// ---------------------------------------------------------------------------
// 17. labEntries — lab experiments / interactive demos
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LabStatus {
    Stable,
    Beta,
    Experimental,
    Archived,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabEntry {
    pub id: String,
    pub title: String,
    pub slug: Option<String>,
    pub description: String,
    pub status: LabStatus,
    pub date: String,
    pub source_url: Option<String>,
    pub entry_point: Option<String>,
    pub fallback_image: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub memory_budget: i32,
    #[serde(default)]
    pub required_features: Vec<String>,
    pub order: i32,
    pub visible: bool,
}

// ---------------------------------------------------------------------------
// 18. blogPosts — long-form writing
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlogPost {
    pub id: String,
    pub title: String,
    pub slug: String,
    pub content: Option<String>,
    pub excerpt: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub published_at: Option<String>,
    pub cover_image: Option<String>,
    pub visible: bool,
}

// ---------------------------------------------------------------------------
// 19. galleryItems — image / video gallery
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GalleryItem {
    pub id: String,
    pub title: String,
    pub thumbnail_url: Option<String>,
    pub full_url: Option<String>,
    #[serde(default)]
    pub category: Vec<String>,
    pub year: Option<i32>,
    pub description: Option<String>,
    pub mux_playback_id: Option<String>,
    pub order: i32,
    pub visible: bool,
}

// ---------------------------------------------------------------------------
// 20. featureFlags — boolean key/value toggles with category
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureFlag {
    pub id: String,
    pub key: String,
    pub enabled: bool,
    pub category: String,
}

// ---------------------------------------------------------------------------
// 21. likesCategories — curated list of "things I like" (bullets grouped)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LikesCategory {
    pub id: String,
    pub title: String,
    pub items: Vec<String>,
    pub order: i32,
    pub visible: bool,
}

// ---------------------------------------------------------------------------
// 22. giftsConfig — "things I wish were given to me" manifesto (singleton)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GiftsConfig {
    pub id: String,
    pub title: String,
    pub manifesto: String,
    pub call_to_action: Option<String>,
    pub contact_email: Option<String>,
    pub visible: bool,
}

// ---------------------------------------------------------------------------
// 23. minorEntries — one-liner bullets grouped by category
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinorEntry {
    pub id: String,
    pub category: String,
    pub text: String,
    pub year: Option<i32>,
    pub note: Option<String>,
    pub order: i32,
    pub visible: bool,
}

// ---------------------------------------------------------------------------
// 24. pages — composable page-first platform
// ---------------------------------------------------------------------------

/// One configurable section attached to a `Page`. `config`, `theme_overrides`
/// and `meta` fields are `v.any()` on the Convex side, so they stay `JsonValue`
/// here — the concrete shape depends on `section_type`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageSection {
    /// Discriminator for the section renderer (e.g. "hero", "works-grid").
    pub section_type: String,
    /// Arbitrary config blob — shape determined by `section_type`.
    pub config: JsonValue,
    pub data_table: Option<String>,
    pub order: i32,
    pub theme_overrides: Option<JsonValue>,
    pub spacing_before: Option<f64>,
    pub spacing_after: Option<f64>,
}

/// SEO metadata for a page.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PageMeta {
    pub title: Option<String>,
    pub description: Option<String>,
    pub og_image: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page {
    pub id: String,
    pub page_id: String,
    pub label: String,
    pub route: String,
    pub nav_label: Option<String>,
    pub nav_order: i32,
    pub nav_visible: bool,
    pub visible: bool,
    pub archived: Option<bool>,
    #[serde(default)]
    pub sections: Vec<PageSection>,
    pub theme_overrides: Option<JsonValue>,
    pub meta: Option<PageMeta>,
}

// ---------------------------------------------------------------------------
// 25. thumbnailConfig — per-section thumbnail layout settings
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ThumbnailDisplayMode {
    Grid,
    List,
    Carousel,
    Masonry,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThumbnailConfig {
    pub id: String,
    /// Which section this config applies to (`"works"`, `"academia"`, `"likes"`, …).
    pub section: String,
    pub display_mode: ThumbnailDisplayMode,
    pub columns: Option<i32>,
    pub show_preview: bool,
    pub preview_on_hover: bool,
    /// e.g. `"16:9"`, `"4:3"`, `"1:1"`.
    pub aspect_ratio: Option<String>,
}

// ---------------------------------------------------------------------------
// 26. displayConfig — per-section view mode + animation background
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum DisplayViewMode {
    Grid,
    CaseStudy,
    MinimalList,
    PixelUniverse,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AnimationBg {
    None,
    Conway,
    Kanagawa,
    Balatro,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayConfig {
    pub id: String,
    pub section: String,
    pub view_mode: DisplayViewMode,
    pub animation_bg: AnimationBg,
    pub animation_speed: f64,
    pub animation_opacity: f64,
    pub immune: bool,
}

// ---------------------------------------------------------------------------
// 27. githubProjects — synced from GitHub API
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GithubProject {
    pub id: String,
    pub repo_name: String,
    pub description: String,
    pub language: Option<String>,
    pub url: String,
    pub category: String,
    pub enabled: bool,
    pub featured: bool,
    pub order: i32,
    /// Unix epoch milliseconds of last sync.
    pub last_synced: i64,
}
