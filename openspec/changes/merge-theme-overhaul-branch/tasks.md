# Tasks: merge-theme-overhaul-branch

## Phase 1 — Hero layout modes
- [ ] Implement `HeroLayout` enum in `shared/src/types/hero.rs`: `Diptych`, `Editorial`, `Stacked`
- [ ] Create `frontend/src/components/hero/HeroDiptych.rs` Leptos component
- [ ] Create `frontend/src/components/hero/HeroEditorial.rs` Leptos component
- [ ] Create `frontend/src/components/hero/HeroStacked.rs` Leptos component
- [ ] Wire `heroConfig.layout` from API to component switch in `HomePage`
- [ ] Verify all three layouts render correctly at 375px, 768px, and 1440px

## Phase 2 — Convex-wired sections (ported to REST)
- [ ] Port Terminal section: fetch `terminalConfig` from `GET /api/config/terminal`; mount Svelte 5 island
- [ ] Port Process section: fetch `processConfig` from `GET /api/config/process`; render cycle phases
- [ ] Port OS section: fetch `osConfig` from `GET /api/config/os`; mount Svelte 5 OS desktop island
- [ ] Verify each section renders with live data from Postgres

## Phase 3 — Settings Drawer UI panel
- [ ] Create `frontend/src/components/admin/SettingsDrawer.rs` Leptos component
- [ ] Drawer must include: theme switcher (4 themes), font switcher (5 typefaces), layout selector, section visibility toggles
- [ ] Wire drawer open/close to keyboard shortcut `,` (comma) and touch gesture
- [ ] Persist preferences to `localStorage`; sync changed values to `PATCH /api/config/site`
- [ ] Verify drawer is accessible (WCAG 4.1.3 focus trap, ARIA dialog role)

## Phase 4 — Crop truth table configurator
- [ ] Create `frontend/src/components/admin/CropTruthTable.rs` Leptos component
- [ ] Display a grid of all `works_entries` with thumbnail preview, `focalX`, `focalY`, `zoom` fields
- [ ] Support inline editing of focal point via drag handle on thumbnail
- [ ] Persist changes via `PATCH /api/works/:id` with `{ focalX, focalY, zoom }` payload
- [ ] Verify drag handle works on mobile touch (375px)

## Phase 5 — Mobile admin kernel
- [ ] Create `frontend/src/components/admin/MobileAdminKernel.rs` bottom-sheet component
- [ ] Compartments: Site Config, Sections, Works, CV, Terminal, OS, Process
- [ ] Each compartment is a collapsible accordion with its edit controls
- [ ] Bottom sheet activates via long-press on the admin fab (floating action button)
- [ ] Verify bottom sheet renders correctly on iPhone SE (375x667)
