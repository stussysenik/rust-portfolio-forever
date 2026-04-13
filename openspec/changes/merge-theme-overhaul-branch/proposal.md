# Proposal: merge-theme-overhaul-branch

## Why
The source project's `feat/theme-overhaul` branch contains 20+ unmerged commits that introduce substantial new capabilities: hero diptych/editorial/stacked layout modes, Convex-wired Terminal/Process/OS sections, a consolidated Settings Drawer UI panel, a crop truth table configurator for image focal points, and a mobile admin kernel with compartmentalised controls. These features must be captured as requirements before the port so they are not lost in the translation from SvelteKit to Leptos.

## What
- Document all four major feature groups as requirements with Scenario blocks
- Map each feature to the equivalent Rust/Leptos implementation target
- Provide a task list ordered by dependency (hero layouts first, then settings drawer, then crop table, then admin kernel)

## Scope
- `openspec/changes/merge-theme-overhaul-branch/` (this proposal only)
- Implementation will touch `frontend/src/components/hero/`, `frontend/src/components/admin/`, `frontend/src/islands/`

## Non-goals
- Full Convex wiring (replaced by Loco.rs REST endpoints from `port-convex-schema-to-loco-rs`)
- Dark/light auto-detection (tracked under `add-design-system-scss-foundation`)
- Blog CMS editor
