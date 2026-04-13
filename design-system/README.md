# Design System

SCSS design system ported from the SvelteKit `portfolio-forever` project.
Atomic Design architecture · 4 themes · 5 typefaces · WCAG 2.2 AA (AAA for accessible theme).

## Structure

```
design-system/
├── tokens/          Layer 0 — design decisions as CSS custom properties
│   ├── _colors.scss     OKLCH palettes × 4 themes
│   ├── _typography.scss Fluid type scale + 5 typefaces
│   ├── _spacing.scss    8px-grid scale + containers
│   ├── _motion.scss     Duration/easing + prefers-reduced-motion
│   └── _index.scss      @forward barrel
├── global/          Layer 1 — page-level foundations
│   ├── _reset.scss      Modern CSS reset
│   └── _base.scss       html/body + WCAG focus + skip link
├── atoms/           Layer 2 — single-responsibility primitives
│   ├── _button.scss     .btn + primary/secondary/ghost variants
│   ├── _input.scss      .input base + error/success states
│   ├── _link.scss       .link inline + quiet/external modifiers
│   └── _badge.scss      .badge + color variants
├── molecules/       Layer 3 — compositions of 2–4 atoms
│   ├── _card.scss       .card + header/body/footer slots
│   ├── _nav-item.scss   .nav-item + active/icon modifiers
│   └── _form-field.scss .form-field = label + input + error
├── organisms/       Layer 4 — full page-region components
│   ├── _nav.scss        .nav + mobile menu + sticky variant
│   ├── _hero.scss       .hero + stacked/diptych/editorial layouts
│   └── _footer.scss     .footer + link columns + legal bar
└── main.scss        Single import entry point
```

## 4 Themes

Switch theme by setting `data-theme` on `<html>` (or any ancestor):

| Theme | `data-theme` | Character |
|---|---|---|
| Minimal (default) | `minimal` or omit | Warm-neutral, OKLCH blue accent |
| Studio | `studio` | True achromatic (R=G=B), zero chroma |
| Darkroom | `darkroom` | Reference dark, ~5 cd/m², cyan signals |
| Accessible | `accessible` | WCAG AAA, maximum contrast |

The **60/30/10 rule** applies in every theme: 60% background/neutral surfaces, 30% text/secondary hierarchy, 10% accent/signal color.

## 5 Typefaces

Switch typeface by setting `data-font` on `<html>`:

| Key | `data-font` | Use |
|---|---|---|
| Inter | `inter` (default) | Neutral workhorse, variable font |
| JetBrains Mono | `mono` | Structured/technical |
| Crimson Pro | `serif` | Editorial/literary |
| Fira Code | `code` | Developer, ligature-heavy |
| Space Grotesk | `display` | Expressive/display |

## Consuming from the Frontend

```scss
// Import the full system
@use 'path/to/design-system/main';

// Or cherry-pick a layer
@use 'path/to/design-system/tokens/colors';
```

In HTML, wire up both attributes on the root element:
```html
<html data-theme="minimal" data-font="inter">
```

## Key Token Categories

- **Colors**: `--color-bg`, `--color-fg`, `--color-accent`, `--color-muted`, `--color-border`, `--color-link`, `--color-success`, `--color-warning`, `--color-error`
- **Type scale**: `--text-xs` → `--text-5xl` (fluid `clamp()` values)
- **Spacing**: `--space-0` → `--space-64` (8px base grid)
- **Motion**: `--dur-fast` (150ms), `--dur-base` (300ms), `--dur-slow` (500ms)
