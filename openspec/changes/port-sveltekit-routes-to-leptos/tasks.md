# Tasks: port-sveltekit-routes-to-leptos

## Phase 1 — Router scaffold
- [ ] Add `leptos_router` to `frontend/Cargo.toml`
- [ ] Define `<App>` component in `frontend/src/app.rs` with `<Router>` wrapping all routes
- [ ] Add all 17 route paths: `/`, `/works`, `/talks`, `/likes`, `/blog`, `/blog/:slug`, `/gifts`, `/cv`, `/terminal`, `/process`, `/gallery`, `/labs`, `/os`, `/minor`, `/scratchpad`, `/academia`, `/admin`
- [ ] Verify `cargo leptos serve` loads the root route with no panics

## Phase 2 — Content routes (data-fetching)
- [ ] `/` (home): `HomePage` component — fetches `siteConfig`, `heroConfig` via `create_resource`
- [ ] `/works`: `WorksPage` — fetches `works_entries` paginated list
- [ ] `/cv`: `CvPage` — fetches `cv_profile`, `cv_entries` (grouped by type)
- [ ] `/blog`: `BlogPage` — fetches visible `blog_posts` list
- [ ] `/blog/:slug`: `BlogPostPage` — fetches single post by slug
- [ ] `/academia`: `AcademiaPage` — fetches `academic_entries`
- [ ] `/talks`: `TalksPage` — fetches `talks_entries`
- [ ] `/likes`: `LikesPage` — fetches `likes_categories`
- [ ] `/gallery`: `GalleryPage` — fetches `gallery_items`
- [ ] `/labs`: `LabsPage` — fetches `lab_entries`
- [ ] `/minor`: `MinorPage` — fetches `minor_entries`
- [ ] `/gifts`: `GiftsPage` — fetches `gifts_config`
- [ ] `/scratchpad`: `ScratchpadPage` — static, no data fetch

## Phase 3 — Svelte 5 island routes
- [ ] `/terminal`: mount `Terminal.svelte` island in `frontend/src/islands/`; wire `terminalConfig` JSON prop
- [ ] `/os`: mount `OsDesktop.svelte` island; wire `osConfig` JSON prop
- [ ] `/process`: mount `ProcessCycle.svelte` island; wire `processConfig` JSON prop

## Phase 4 — SSR hydration
- [ ] Enable Leptos SSR feature flags in `frontend/Cargo.toml`
- [ ] Verify Loco.rs serves pre-rendered HTML for each route (test with `curl`)
- [ ] Verify WASM hydrates in-place without flash of unstyled content (FOUC)
- [ ] Set `<meta name="description">` per route using `leptos_meta`

## Phase 5 — Accessibility
- [ ] Add skip-to-main link on all routes (WCAG 2.4.1)
- [ ] Verify keyboard tab order on `/works` (WCAG 2.1.1)
- [ ] Verify focus is managed on route transitions (WCAG 2.4.3)
- [ ] Run `@axe-core/playwright` on all 17 routes; fix all critical violations
- [ ] Verify all interactive elements have accessible names (WCAG 4.1.2)
