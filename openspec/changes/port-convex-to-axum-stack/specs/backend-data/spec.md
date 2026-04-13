# Spec: backend-data

## ADDED Requirements

### Requirement: SeaORM entities cover every Convex table
The backend SHALL expose 27 SeaORM entity modules under `backend/src/models/`, one per table declared in `~/Desktop/portfolio-forever/convex/schema.ts:4-420`. CamelCase Convex fields MUST map to snake_case Rust columns. Convex `v.array(...)` types MUST map to SeaORM `Json` columns; Convex `v.any()` MUST map to `serde_json::Value` via SeaORM `Json`. Optional Convex fields MUST map to `Option<T>`.

#### Scenario: cvEntries entity has every field
- **Given** the source at `~/Desktop/portfolio-forever/convex/schema.ts:5-26`
- **When** a developer opens `backend/src/models/cv_entry.rs`
- **Then** `Model` contains `id: Uuid`, `entry_type: String`, `title: String`, `organization: Option<String>`, `location: Option<String>`, `start_date: String`, `end_date: Option<String>`, `description: Option<String>`, `highlights: Json`, `tools: Json`, `collaborators: Json`, `url: Option<String>`, `order: i32`, `visible: bool`

#### Scenario: worksEntries captures styleOverrides as JSON
- **Given** `~/Desktop/portfolio-forever/convex/schema.ts:97-104` declares a nested `styleOverrides` object
- **When** `backend/src/models/works_entry.rs` is generated
- **Then** a column `style_overrides: Option<Json>` exists on the `Model`
- **And** `shared::models::WorksEntry::style_overrides` uses `Option<serde_json::Value>`

#### Scenario: pages table captures polymorphic sections array
- **Given** `~/Desktop/portfolio-forever/convex/schema.ts:333-359`
- **When** `backend/src/models/page.rs` is generated
- **Then** `sections: Json` stores the full array and `theme_overrides: Option<Json>`, `meta: Option<Json>` mirror Convex

### Requirement: Single consolidated migration creates all 27 tables
`backend/migration/src/m20240101_000001_create_content_and_sections.rs` SHALL declare 27 `Table::create` invocations plus every index Convex declares. Running `Migrator::up` on an empty database MUST leave exactly those 27 tables and one `seaql_migrations` row.

#### Scenario: fresh DB boot creates every table
- **Given** an empty Postgres database
- **When** the backend runs `migration::Migrator::up`
- **Then** exactly 27 content tables exist in the `public` schema
- **And** index `idx_cv_entries_type_order` covers `(type, order)` on `cv_entries`
- **And** index `idx_pages_route` covers `(route)` on `pages`
- **And** `seaql_migrations` contains exactly one migration row

#### Scenario: migration is idempotent
- **Given** a database where this migration has already been applied
- **When** `Migrator::up` runs again
- **Then** no error is raised and no new tables or indexes are created
