# Tasks: port-convex-to-axum-stack

## Phase 1 — Data layer (Agent A)
- [ ] Verify existing entities are field-complete: `cv_entry`, `content`, `hero_config`, `os_config`, `process_config`, `section_registry`, `site_config`, `terminal_config`, `theme`, `admin_history`
- [ ] Create `backend/src/models/cv_language.rs` for Convex `cvLanguages`
- [ ] Create `backend/src/models/cv_profile.rs` for Convex `cvProfile`
- [ ] Create `backend/src/models/cv_section.rs` for Convex `cvSections`
- [ ] Create `backend/src/models/academic_entry.rs` for Convex `academicEntries`
- [ ] Create `backend/src/models/works_entry.rs` for Convex `worksEntries` (includes `style_overrides: Option<Json>`)
- [ ] Create `backend/src/models/talks_entry.rs` for Convex `talksEntries`
- [ ] Create `backend/src/models/feature_flag.rs` for Convex `featureFlags`
- [ ] Create `backend/src/models/likes_category.rs` for Convex `likesCategories`
- [ ] Create `backend/src/models/gallery_item.rs` for Convex `galleryItems`
- [ ] Create `backend/src/models/minor_entry.rs` for Convex `minorEntries`
- [ ] Create `backend/src/models/lab_entry.rs` for Convex `labEntries`
- [ ] Create `backend/src/models/hero_case_study.rs` for Convex `heroCaseStudies`
- [ ] Create `backend/src/models/blog_post.rs` for Convex `blogPosts`
- [ ] Create `backend/src/models/page.rs` for Convex `pages`
- [ ] Create `backend/src/models/thumbnail_config.rs` for Convex `thumbnailConfig`
- [ ] Create `backend/src/models/display_config.rs` for Convex `displayConfig`
- [ ] Create `backend/src/models/gifts_config.rs` for Convex `giftsConfig`
- [ ] Create `backend/src/models/github_project.rs` for Convex `githubProjects`
- [ ] Register every new module in `backend/src/models/mod.rs` and update the doc comment
- [ ] Expand `m20240101_000001_create_content_and_sections.rs` to create all 27 tables with indexes
- [ ] `cargo build -p portfolio-backend` compiles, entities no longer produce dead-code warnings

## Phase 2 — API layer (Agent B)
- [ ] Replace `NOT_IMPLEMENTED` stubs in `backend/src/routes/content.rs` with SeaORM queries
- [ ] Replace stubs in `backend/src/routes/cv.rs` (profile + entries + languages + sections)
- [ ] Replace stubs in `backend/src/routes/hero.rs`, `sections.rs`, `site_config.rs`, `themes.rs`, `terminal.rs`, `process.rs`, `os.rs`
- [ ] Create `backend/src/routes/works.rs` with list/get/create/update/delete + reorder
- [ ] Create `backend/src/routes/talks.rs`
- [ ] Create `backend/src/routes/likes.rs`
- [ ] Create `backend/src/routes/gallery.rs`
- [ ] Create `backend/src/routes/gifts.rs`
- [ ] Create `backend/src/routes/labs.rs`
- [ ] Create `backend/src/routes/minor.rs`
- [ ] Create `backend/src/routes/academia.rs`
- [ ] Create `backend/src/routes/blog.rs`
- [ ] Create `backend/src/routes/pages.rs`
- [ ] Create `backend/src/routes/github.rs`
- [ ] Create `backend/src/routes/feature_flags.rs`
- [ ] Create `backend/src/routes/admin_history.rs`
- [ ] Update `backend/src/routes/mod.rs` to declare every new module
- [ ] Update `backend/src/main.rs::build_router` to merge every new router
- [ ] `rg 'NOT_IMPLEMENTED|TODO' backend/src/routes` exits non-zero

## Phase 3 — Shared types (Agent C)
- [ ] Replace every `TODO: full field mapping` struct in `shared/src/models.rs` with full field parity
- [ ] Add missing structs: `CvLanguage`, `CvSection`, `ThumbnailConfig`, `DisplayConfig`
- [ ] Add `*Create` and `*Update` DTOs in `shared/src/api.rs` for every new resource
- [ ] `cargo build -p portfolio-shared` green
- [ ] `cargo build -p portfolio-shared --target wasm32-unknown-unknown` green

## Phase 4 — Verify + archive (orchestrator)
- [ ] `cargo build -p portfolio-backend` → 0 errors, 0 dead-code entity warnings
- [ ] `cargo build -p portfolio-shared --target wasm32-unknown-unknown` → green
- [ ] `openspec validate port-convex-to-axum-stack --strict --no-interactive` passes
- [ ] Update `tasks/todo.md` review with honest coverage %
