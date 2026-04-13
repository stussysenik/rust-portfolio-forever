# Tasks: port-convex-schema-to-loco-rs

## Phase 1 — Shared types crate
- [ ] Create `shared/src/lib.rs` with Serde-derived structs for all 27 entities
- [ ] Expose WASM bindings via `wasm-bindgen` for the 5 most-used types: `CvProfile`, `WorksEntry`, `HeroConfig`, `SiteConfig`, `Themes`
- [ ] Add `shared/` to Cargo workspace in root `Cargo.toml`

## Phase 2 — SeaORM migrations (by domain group)
- [ ] Migration M001: `cv_entries`, `cv_languages`, `cv_profile`, `cv_sections`
- [ ] Migration M002: `works_entries`, `gallery_items`, `hero_case_studies`, `hero_config`
- [ ] Migration M003: `talks_entries`, `academic_entries`, `lab_entries`, `minor_entries`
- [ ] Migration M004: `likes_categories`, `blog_posts`, `gifts_config`
- [ ] Migration M005: `process_config`, `os_config`, `terminal_config`
- [ ] Migration M006: `site_config`, `feature_flags`, `themes`, `admin_history`
- [ ] Migration M007: `thumbnail_config`, `display_config`, `section_registry`, `pages`, `github_projects`
- [ ] Run `sea-orm-cli migrate up` against local Postgres; verify all tables created

## Phase 3 — SeaORM entities
- [ ] Generate entity files via `sea-orm-cli generate entity` for all tables
- [ ] Add custom index queries matching Convex indexes (by_order, by_type, by_section, etc.)
- [ ] Add `visible` scope: default query filter `WHERE visible = true`

## Phase 4 — Loco.rs controllers
- [ ] `ContentController`: CRUD for `works_entries`, `academic_entries`, `talks_entries`
- [ ] `CvController`: CRUD for `cv_entries`, `cv_languages`, `cv_profile`, `cv_sections`
- [ ] `ConfigController`: read/update for `site_config`, `hero_config`, `terminal_config`, `process_config`, `os_config`, `gifts_config`
- [ ] `SectionController`: `section_registry`, `pages`, `display_config`, `thumbnail_config`
- [ ] `ThemeController`: `themes`, `feature_flags`, `admin_history`
- [ ] `GithubController`: `github_projects` with cron-based GitHub API sync
- [ ] `BlogController`: `blog_posts` with slug-based lookup

## Phase 5 — Seed scripts
- [ ] `ruby-dsl/seeds/cv.rb`: populate `cv_profile`, `cv_entries`, `cv_languages`
- [ ] `ruby-dsl/seeds/works.rb`: populate `works_entries` with sample projects
- [ ] `ruby-dsl/seeds/config.rb`: populate `site_config`, `hero_config`, `section_registry`
- [ ] Verify `ruby ruby-dsl/seeds/all.rb` completes against fresh Postgres with no errors

## Phase 6 — Verification
- [ ] `cargo test` in `backend/` passes all model + controller unit tests
- [ ] Integration test: GET `/api/works` returns paginated JSON matching `WorksEntry` shared type
- [ ] Integration test: PATCH `/api/cv/profile` updates and returns updated `CvProfile`
