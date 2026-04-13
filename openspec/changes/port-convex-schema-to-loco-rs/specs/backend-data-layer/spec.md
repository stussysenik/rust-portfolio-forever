## ADDED Requirements

### Requirement: SeaORM migrations for all 27 Convex tables
All tables from `convex/schema.ts` in the source project MUST be expressed as SeaORM migration files. Each table SHALL preserve column names (snake_case), data types, indexes, and the `visible` boolean present on content tables.

Tables to migrate: `cv_entries`, `cv_languages`, `cv_profile`, `cv_sections`, `works_entries`, `talks_entries`, `site_config`, `feature_flags`, `likes_categories`, `process_config`, `os_config`, `gifts_config`, `thumbnail_config`, `display_config`, `hero_config`, `gallery_items`, `minor_entries`, `lab_entries`, `hero_case_studies`, `blog_posts`, `section_registry`, `pages`, `themes`, `admin_history`, `terminal_config`, `github_projects`, `academic_entries`

#### Scenario: Fresh Postgres migration
- **WHEN** `sea-orm-cli migrate up` is run against an empty Postgres database
- **THEN** all 27 tables are created with correct columns and indexes; `sea-orm-cli migrate status` shows all migrations as applied with no pending items

#### Scenario: Migration idempotency
- **WHEN** `sea-orm-cli migrate up` is run again after all migrations have already been applied
- **THEN** the command exits with code 0 and makes no schema changes

#### Scenario: Rollback of last migration
- **WHEN** `sea-orm-cli migrate down 1` is run after all migrations are applied
- **THEN** only the last migration group is reversed and the previous table state is intact

### Requirement: CRUD REST endpoints via Loco.rs controllers
Each entity group SHALL expose JSON REST endpoints under `/api/<resource>` with standard CRUD operations. Responses MUST conform to types defined in the `shared/` crate.

#### Scenario: List works entries with pagination
- **WHEN** `GET /api/works?limit=10&offset=0` is called with 15 visible `works_entries` rows in the database
- **THEN** the response is `200 OK` with a JSON array of 10 `WorksEntry` objects ordered by `order` ASC

#### Scenario: Create CV entry returns 201
- **WHEN** `POST /api/cv/entries` is called with a valid `CvEntryCreate` JSON body
- **THEN** the response is `201 Created` with the persisted `CvEntry` including a generated UUID `id`

#### Scenario: Update site config
- **WHEN** `PATCH /api/config/site` is called with `{ "mode": "multi-page" }`
- **THEN** the response is `200 OK` with the full updated `SiteConfig` and the database row reflects the change

#### Scenario: Hidden rows excluded from public endpoints
- **WHEN** `GET /api/works` is called without admin authentication and a `works_entry` with `visible = false` exists
- **THEN** the hidden entry does NOT appear in the response

#### Scenario: Slug-based blog post lookup
- **WHEN** `GET /api/blog/hello-world` is called and a `blog_posts` row with `slug = "hello-world"` exists
- **THEN** the response is `200 OK` with the matching `BlogPost` object

### Requirement: Shared types crate for frontend-backend type safety
All entities used by both the Rust backend and the Leptos/Svelte frontend MUST be defined once in `shared/src/` as `serde`-derived structs. The five most-used types (`CvProfile`, `WorksEntry`, `HeroConfig`, `SiteConfig`, `Themes`) SHALL additionally expose WASM bindings via `wasm-bindgen`.

#### Scenario: Type parity between backend and frontend
- **WHEN** both `backend/` and `frontend/` import `shared::WorksEntry` and `cargo build` is run in each
- **THEN** both builds succeed with no type mismatch errors

#### Scenario: WASM binding available in Leptos component
- **WHEN** `wasm-pack build` is run in `frontend/` and a Leptos component imports `WorksEntry` from the generated WASM bindings
- **THEN** the TypeScript types align with the Rust struct fields and the component compiles

### Requirement: GitHub projects sync job
The `github_projects` table SHALL be populated and kept fresh via a scheduled sync from the GitHub API. The sync MUST run on a configurable interval and respect GitHub rate limits.

#### Scenario: Initial sync populates table
- **WHEN** the sync job runs with `GITHUB_TOKEN` set and `github_projects` table empty
- **THEN** all public repositories from the configured GitHub account are inserted with `last_synced` set to the current Unix timestamp

#### Scenario: Incremental sync upserts without duplicates
- **WHEN** the sync job runs again after an initial sync
- **THEN** existing rows are updated via upsert on `repo_name` and no duplicate rows are created

### Requirement: Admin history audit trail for all config mutations
Every mutation to a config table MUST append a row to `admin_history` recording the table name, field, old value, new value, and Unix timestamp. This enables undo operations and audit review.

#### Scenario: Config change is recorded
- **WHEN** `PATCH /api/config/hero` is called with `{ "layout": "editorial" }` while `hero_config.layout` is `"diptych"`
- **THEN** a new row in `admin_history` contains `{ table: "hero_config", field: "layout", old_value: "diptych", new_value: "editorial", timestamp: <now> }`

#### Scenario: History query returns ordered results
- **WHEN** `GET /api/admin/history?table=hero_config&limit=10` is called after multiple config changes
- **THEN** the response is `200 OK` with up to 10 `admin_history` rows for `hero_config` ordered by `timestamp` DESC
