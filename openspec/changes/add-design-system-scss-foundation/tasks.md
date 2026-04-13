# Tasks: add-design-system-scss-foundation

## Phase 1 — Token extraction
- [ ] Create `design-system/tokens/_color.scss` with OKLCH values for all 4 themes (primary, secondary, accent, surface, on-surface, error, success)
- [ ] Create `design-system/tokens/_typography.scss` with `--font-sans`, `--font-mono`, `--font-serif`, `--font-code`, `--font-space` custom properties
- [ ] Create `design-system/tokens/_spacing.scss` with 4px base scale (4, 8, 12, 16, 24, 32, 48, 64, 96, 128)
- [ ] Create `design-system/tokens/_motion.scss` with `--duration-fast`, `--duration-base`, `--duration-slow` and easing functions
- [ ] Create `design-system/tokens/_index.scss` that forwards all token partials

## Phase 2 — Theme definitions
- [ ] Create `design-system/themes/_minimal.scss` with `[data-theme="minimal"]` selector and OKLCH color assignments
- [ ] Create `design-system/themes/_studio.scss` with `[data-theme="studio"]` selector
- [ ] Create `design-system/themes/_darkroom.scss` with `[data-theme="darkroom"]` selector (dark base, high-contrast accents)
- [ ] Create `design-system/themes/_accessible.scss` with `[data-theme="accessible"]` selector (WCAG 2.2 AAA contrast ratios)
- [ ] Verify each theme passes `contrast-ratio` check: primary text on surface >= 4.5:1 (AA); accessible theme >= 7:1 (AAA)

## Phase 3 — Typography
- [ ] Add `@font-face` declarations for all 5 typefaces in `design-system/typography/_faces.scss`
- [ ] Create `design-system/typography/_scale.scss` with modular type scale (1.25 ratio, 7 steps)
- [ ] Create `design-system/typography/_utilities.scss` with `.text-xs` through `.text-4xl` utility classes

## Phase 4 — Atoms and molecules
- [ ] Port `Button` atom: `.btn`, `.btn--primary`, `.btn--ghost`, `.btn--icon` variants
- [ ] Port `Badge` atom: `.badge`, `.badge--accent`, `.badge--muted`
- [ ] Port `Card` molecule: `.card`, `.card__header`, `.card__body`, `.card__footer`
- [ ] Port `Tag` atom: `.tag` with theme-aware background
- [ ] Port `Divider` atom: `.divider` (horizontal rule with token-based color)

## Phase 5 — Integration
- [ ] Create `design-system/base.scss` that imports tokens + themes + typography
- [ ] Add `design-system/package.json` with `"main": "base.scss"` for SCSS importer resolution
- [ ] Import `design-system/base.scss` in `frontend/src/app.scss`
- [ ] Verify `cargo leptos serve` compiles SCSS without errors
- [ ] Verify theme switching (`[data-theme]` attribute change) updates all token-dependent styles live
