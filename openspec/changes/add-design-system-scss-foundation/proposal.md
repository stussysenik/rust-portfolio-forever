# Proposal: add-design-system-scss-foundation

## Why
The source project's design tokens are split across `src/lib/data/tokens.ts` and `src/app.css` in a SvelteKit structure. The target project needs a standalone `design-system/` workspace that can be consumed by Leptos (via CSS custom properties) and Svelte 5 islands alike. Centralising tokens enables consistent theming, OKLCH-native color computation, and a single source of truth for the 4 themes and 5 typefaces.

## What
- Port SCSS atoms, molecules, and organism classes from the source project
- 4 themes as CSS data-attribute selectors: `[data-theme="minimal"]`, `[data-theme="studio"]`, `[data-theme="darkroom"]`, `[data-theme="accessible"]`
- OKLCH color values for all color tokens (no hex or rgb in design system files)
- 60/30/10 color distribution enforced by token naming convention
- 5 typeface tokens wired to `@font-face` declarations and `--font-*` custom properties
- `design-system/` as a standalone SCSS package consumable by both frontend targets

## Scope
- `design-system/tokens/`, `design-system/base.scss`, `design-system/themes/`, `design-system/typography/`, `design-system/components/`

## Non-goals
- Storybook or component documentation site
- CSS-in-JS / Tailwind integration
- Font hosting (uses Google Fonts CDN links for now)
