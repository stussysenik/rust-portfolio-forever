## ADDED Requirements

### Requirement: OKLCH-native color tokens for all 4 themes
All color values in the design system MUST use the OKLCH color space. No hex, RGB, or HSL values are permitted in design system token files. Each theme SHALL define the full set of semantic color roles: `primary`, `on-primary`, `secondary`, `on-secondary`, `accent`, `surface`, `on-surface`, `error`, `success`, `muted`.

Themes: `minimal` (light, default), `studio` (warm light), `darkroom` (dark), `accessible` (high-contrast light targeting WCAG 2.2 AAA)

#### Scenario: All color tokens use OKLCH syntax
- **WHEN** `design-system/tokens/_color.scss` is compiled and the output CSS is inspected
- **THEN** every color custom property value begins with `oklch(` and contains no `#`, `rgb(`, or `hsl(` literals

#### Scenario: Accessible theme meets AAA contrast
- **WHEN** the `accessible` theme is active (`[data-theme="accessible"]`) and `axe-core` contrast checks run on the `/works` page
- **THEN** all text-on-background combinations report a contrast ratio of 7:1 or greater (WCAG 2.2 criterion 1.4.6 Enhanced)

#### Scenario: 60/30/10 color distribution in minimal theme
- **WHEN** the `minimal` theme is active and a design review is conducted on the home page
- **THEN** `--color-surface` family covers approximately 60% of visible area, `--color-secondary` approximately 30%, and `--color-accent` approximately 10%

### Requirement: Five typeface tokens with CSS custom properties
The design system SHALL expose five font-family custom properties, each wired to a `@font-face` declaration. The active typeface MUST be controlled by a `[data-font]` attribute on `<html>` set by the FontSwitcher component.

Typefaces: Inter (`--font-sans`), JetBrains Mono (`--font-mono`), Crimson Pro (`--font-serif`), Fira Code (`--font-code`), Space Grotesk (`--font-space`)

#### Scenario: Default font applies without data-font attribute
- **WHEN** no `data-font` attribute is set on `<html>` and any page renders
- **THEN** `font-family: var(--font-sans)` resolves to `Inter` (the default typeface)

#### Scenario: Font switch applies without page reload
- **WHEN** the user selects "Space Grotesk" in the FontSwitcher and confirms
- **THEN** `data-font="space"` is set on `<html>`, `--font-sans` resolves to `Space Grotesk`, and the visual change is immediate with no page reload

#### Scenario: All five typefaces are loadable
- **WHEN** the design system SCSS is compiled and the page loads with network DevTools open
- **THEN** font requests are made for all five typeface families and each resolves with a 200 status

### Requirement: Responsive atomic CSS classes consumable by Leptos and Svelte 5
The design system SHALL ship atomic CSS classes (`.btn`, `.badge`, `.card`, `.tag`, `.divider`) that work without JavaScript and can be applied in both Leptos `view!` macros and Svelte 5 `class` attributes without duplicate declarations.

#### Scenario: Button atom styled in Leptos component
- **WHEN** a Leptos component renders `<button class="btn btn--primary">Save</button>` with `design-system/base.scss` imported
- **THEN** the button displays with the correct primary background, text color, border-radius, and hover state from the active theme

#### Scenario: Theme hot-swap applies to atoms across both runtimes
- **WHEN** the page has `.btn--primary` elements rendered by both Leptos components and Svelte 5 islands and the user switches from `minimal` to `darkroom` via the Settings Drawer
- **THEN** all `.btn--primary` elements across both rendering contexts update simultaneously to the `darkroom` primary color without a page reload
