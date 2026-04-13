# Proposal: port-convex-to-axum-stack

## Why
`~/Desktop/portfolio-forever` stores portfolio data in Convex. This change replaces Convex with a Rust Axum + SeaORM + Postgres backend so (a) Convex's closed reactive runtime leaves the critical path, (b) all domain types are sharable via the `shared/` crate, and (c) the backend lives inside the Nix flake envelope. The Svelte 5 frontend at `~/Desktop/portfolio-forever` stays intact for this batch — only the data layer swaps. Supersedes `port-convex-schema-to-loco-rs` (Loco was dropped, see `backend/Cargo.toml:3-7`).

## What
- **27 SeaORM entities** under `backend/src/models/` — one per Convex table in `~/Desktop/portfolio-forever/convex/schema.ts:4-420`. Field names, optionality, and types preserved. Expand the 10 existing stubs and add the missing 17.
- **Consolidated migration** `backend/migration/src/m20240101_000001_create_content_and_sections.rs` — currently creates only 2 tables (`content`, `section_registry`); must create all 27 with every Convex-declared index (`by_order`, `by_type_order`, `by_section`, `by_slug`, `by_route`, `by_sectionId`, `by_category_and_order`, `by_key`, `by_pageId`, `by_navOrder`, `by_table_field`, `by_themeId`, `by_repoName`).
- **Axum handlers** under `backend/src/routes/` — replace every `StatusCode::NOT_IMPLEMENTED` with real SeaORM queries whose shapes match the Convex functions in `~/Desktop/portfolio-forever/convex/*.ts`. Add 13 new route modules: `works`, `talks`, `likes`, `gallery`, `gifts`, `labs`, `minor`, `academia`, `blog`, `pages`, `github`, `feature_flags`, `admin_history`.
- **Shared crate** — close every `TODO: full field mapping` in `shared/src/models.rs` and add `*Create` / `*Update` DTOs in `shared/src/api.rs` for every new resource.
- **Compile-green verification** — `cargo build -p portfolio-backend` + `cargo build -p portfolio-shared` with zero dead-code warnings on entities, and `rg 'NOT_IMPLEMENTED|TODO' backend/src/routes` returning no matches.

## Scope
- `backend/src/models/*` (expand 10 → 27 entities)
- `backend/src/routes/*` (kill every stub, add 13 new files)
- `backend/src/main.rs` (register new routers in `build_router`)
- `backend/migration/src/m20240101_000001_create_content_and_sections.rs` (2 → 27 tables)
- `shared/src/models.rs` + `shared/src/api.rs`

## Non-goals
- Physical move of the Svelte frontend into this repo — frontend stays at `~/Desktop/portfolio-forever`
- Leptos UI pages (`frontend/` scaffolding untouched)
- Admin CMS UI, Mux video, Clerk auth, Sentry/PostHog, pixel-engine shaders
- Convex reactive `onUpdate` → SSE/WebSocket replacement (Phoenix Channels, deferred)
- Playwright / axe-core / Storybook / Ruby DSL seeds
- Running migrations against a live Postgres — compile-time smoke only
