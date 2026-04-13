# Spec: shared-types

## ADDED Requirements

### Requirement: Shared Rust types mirror every entity
The `portfolio-shared` crate SHALL declare one Rust struct per Convex table in `shared/src/models.rs`, each derived with `serde::{Serialize, Deserialize}`, with field names that MUST match the SeaORM entity columns exactly. Every existing `TODO: full field mapping` comment MUST be removed once parity is achieved.

#### Scenario: WorksEntry has full field parity
- **Given** `~/Desktop/portfolio-forever/convex/schema.ts:76-105`
- **When** a developer opens `shared/src/models.rs`
- **Then** the `WorksEntry` struct contains `id, title, url, category, preview, preview_mode, video_preview, viewport, cam, object_position, description, tools, year, month, featured, mux_playback_id, focal_x, focal_y, zoom, order, visible, style_overrides` with matching optionality

#### Scenario: shared compiles under wasm target
- **Given** `shared/Cargo.toml`
- **When** `cargo build -p portfolio-shared --target wasm32-unknown-unknown` runs
- **Then** the build is green

#### Scenario: missing structs are added
- **Given** Convex tables `cvLanguages`, `cvSections`, `thumbnailConfig`, `displayConfig`
- **When** a developer opens `shared/src/models.rs`
- **Then** structs `CvLanguage`, `CvSection`, `ThumbnailConfig`, `DisplayConfig` exist with full field parity

### Requirement: API envelope types cover every new resource
`shared/src/api.rs` SHALL expose `*Create` and `*Update` DTOs for every resource that has create/update handlers.

#### Scenario: WorksEntryCreate exists
- **Given** `backend/src/routes/works.rs` accepts `POST /api/v1/works`
- **When** a developer opens `shared/src/api.rs`
- **Then** `WorksEntryCreate` is declared with the same fields as `shared::models::WorksEntry` minus `id`
- **And** `WorksEntryUpdate` declares every field as `Option<T>`
