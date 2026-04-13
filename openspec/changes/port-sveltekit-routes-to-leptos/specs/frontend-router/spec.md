## ADDED Requirements

### Requirement: Leptos router with all 17 route definitions
The Leptos app MUST define all 17 routes matching the SvelteKit source project. Each route SHALL render a dedicated page component. The router MUST support browser history navigation without full page reloads.

Routes: `/`, `/works`, `/talks`, `/likes`, `/blog`, `/blog/:slug`, `/gifts`, `/cv`, `/terminal`, `/process`, `/gallery`, `/labs`, `/os`, `/minor`, `/scratchpad`, `/academia`, `/admin`

#### Scenario: Root route renders home page
- **WHEN** the user navigates to `http://portfolio.localhost:1355/`
- **THEN** the `HomePage` component renders with hero content visible within 2 seconds

#### Scenario: Client-side navigation between routes
- **WHEN** the user is on `/works` and clicks a nav link to `/cv`
- **THEN** the URL updates to `/cv`, the `CvPage` component mounts, and no full page reload occurs (no document request in the Network tab)

#### Scenario: Unknown route returns 404
- **WHEN** the user navigates to `/nonexistent-path`
- **THEN** a `NotFoundPage` component renders and the HTTP status code is 404

### Requirement: SSR pre-rendering with WASM hydration
Every route SHALL produce server-rendered HTML from the Loco.rs server so that the page is readable before JavaScript or WASM loads. WASM MUST hydrate in-place without causing visual layout shift.

#### Scenario: SSR HTML contains meaningful content
- **WHEN** `curl http://portfolio.localhost:1355/works` is executed with no JavaScript support
- **THEN** the response body contains the works section heading and at least one works entry in the raw HTML (not injected by WASM)

#### Scenario: No cumulative layout shift on hydration
- **WHEN** Playwright loads the page with WASM loading throttled to simulate 3G
- **THEN** the Cumulative Layout Shift (CLS) score measured via Lighthouse is below 0.1

### Requirement: Svelte 5 island interop for terminal, OS, and process routes
The `/terminal`, `/os`, and `/process` routes SHALL mount Svelte 5 components as client-only islands. Each island MUST receive its initial data as a JSON prop serialized from the Leptos SSR context.

#### Scenario: Terminal island receives server-side config
- **WHEN** `/terminal` loads and `terminal_config` row exists in Postgres
- **THEN** the `Terminal.svelte` island mounts with `fortunes`, `neofetchFields`, and `asciiLogo` populated from the server-serialized prop without an additional API round-trip

#### Scenario: Island state is isolated between routes
- **WHEN** `/os` and `/terminal` are both open in separate browser tabs
- **THEN** state changes in the terminal island do not affect the OS island (no shared Svelte store leakage between islands)

### Requirement: WCAG 2.2 AA accessibility on all routes
Every route MUST pass automated accessibility scanning and manual keyboard navigation checks. The accessible theme SHALL target WCAG 2.2 AAA contrast ratios.

#### Scenario: Skip-to-main link is the first tab stop
- **WHEN** the user presses Tab as the first action on any route
- **THEN** a "Skip to main content" link becomes visible and, when activated, moves focus to the `<main>` landmark (WCAG 2.4.1)

#### Scenario: Keyboard navigation on works list
- **WHEN** the user presses Tab repeatedly through the `/works` page using keyboard only
- **THEN** every interactive element (project cards, links, filter buttons) receives visible focus in logical DOM order (WCAG 2.1.1 and 2.4.3)

#### Scenario: Focus managed on route transition
- **WHEN** the user activates a nav link via keyboard and the new route mounts
- **THEN** focus moves to the `<main>` landmark or the page heading of the new route (WCAG 2.4.3)

#### Scenario: Zero critical axe-core violations across all routes
- **WHEN** the Playwright + `@axe-core/playwright` scan runs against all 17 routes
- **THEN** zero critical or serious violations are reported in the axe output
