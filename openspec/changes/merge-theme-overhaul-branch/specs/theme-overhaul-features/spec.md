## ADDED Requirements

### Requirement: Hero layout modes (diptych, editorial, stacked)
The hero section on the home page SHALL support three distinct layout modes controlled by `heroConfig.layout`. The active layout MUST be persisted in the database and switchable via the Settings Drawer. All layouts MUST be responsive from 375px to 3840px viewport width.

#### Scenario: Diptych layout renders two equal columns
- **WHEN** `heroConfig.layout` is `"diptych"` in the database and the home page loads at 1440px
- **THEN** the hero renders with a left column showing name/title and a right column showing the featured case study or visual, with each column occupying equal width

#### Scenario: Editorial layout renders asymmetric grid
- **WHEN** `heroConfig.layout` is `"editorial"` and the home page loads
- **THEN** the hero renders in a magazine-style asymmetric grid with a dominant text block and a smaller image inset

#### Scenario: Stacked layout collapses to single column on mobile
- **WHEN** `heroConfig.layout` is `"stacked"` and the home page loads at 375px viewport width
- **THEN** the hero renders as a full-width vertical stack with the name/title block above the visual and no horizontal splitting

#### Scenario: Layout switch persists across page reloads
- **WHEN** the user changes layout from `"diptych"` to `"editorial"` via the Settings Drawer and the change is saved via `PATCH /api/config/hero`
- **THEN** reloading the page shows the editorial layout without requiring any local storage state

### Requirement: Settings Drawer consolidated UI panel
A slide-in settings drawer SHALL be accessible from any page via keyboard shortcut (`,` comma) and touch gesture. It MUST consolidate theme, font, layout, and section controls in one panel.

#### Scenario: Drawer opens via keyboard shortcut
- **WHEN** the user presses `,` (comma) on any page with no modal currently open
- **THEN** the settings drawer slides in from the right, receives focus, and is announced as `role="dialog"` with an accessible label (WCAG 4.1.3)

#### Scenario: Theme switch updates styles immediately
- **WHEN** the settings drawer is open and the user selects `darkroom` from the theme switcher while `minimal` is active
- **THEN** CSS theme variables update immediately on the live page, the selection is saved to `localStorage`, and `PATCH /api/config/site` is called with `{ "theme": "darkroom" }`

#### Scenario: Drawer closes and restores focus on Escape
- **WHEN** the settings drawer is open and the user presses Escape
- **THEN** the drawer closes and focus returns to the element that triggered the drawer (WCAG 2.1.1)

### Requirement: Crop truth table focal-point configurator
The admin area SHALL provide a truth table grid showing all `works_entries` with their current `focalX`, `focalY`, and `zoom` values, and a draggable focal-point crosshair overlaid on each thumbnail. Changes MUST persist immediately via the REST API.

#### Scenario: Truth table renders all visible works
- **WHEN** the admin navigates to the crop truth table and `works_entries` has 15 rows
- **THEN** a grid of 15 thumbnail cards displays, each with a focal-point crosshair overlaid at the stored `focalX`/`focalY` position

#### Scenario: Drag updates focal point and calls API
- **WHEN** the admin drags the focal-point handle on a thumbnail to a new position and releases
- **THEN** `PATCH /api/works/:id` is called with the new `{ focalX, focalY }` values (normalised 0–1); the thumbnail re-renders with the updated crop

#### Scenario: Touch drag works on mobile
- **WHEN** the truth table is loaded on a 375px viewport and the admin touches and drags a focal handle
- **THEN** the drag interaction responds to `touchmove` events and updates the focal point correctly without triggering page scroll

### Requirement: Mobile admin kernel with compartmentalised bottom sheet
A mobile-first admin bottom sheet SHALL provide compartmentalised access to all admin controls via collapsible accordion compartments. It MUST activate via long-press on the admin floating action button (FAB).

#### Scenario: Bottom sheet activates on long-press
- **WHEN** the admin long-presses the FAB for 600ms on a 375px viewport
- **THEN** the bottom sheet slides up and displays accordion compartment headers for: Site Config, Sections, Works, CV, Terminal, OS, Process

#### Scenario: Compartment accordion expands on tap
- **WHEN** the admin taps the "Works" compartment header in the bottom sheet
- **THEN** the Works accordion expands to show works-related controls and all other compartments collapse

#### Scenario: Admin changes propagate to live view without reload
- **WHEN** the admin changes `siteConfig.mode` to `"multi-page"` via the mobile admin kernel and saves
- **THEN** the page layout updates reactively without a full reload
