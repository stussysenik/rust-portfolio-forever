# Spec: backend-api

## ADDED Requirements

### Requirement: Axum handlers match Convex function signatures
For every Convex query/mutation in `~/Desktop/portfolio-forever/convex/*.ts`, an Axum handler SHALL exist in `backend/src/routes/` that accepts the same shape and returns data compatible with the Svelte consumer. HTTP mapping MUST be: Convex `query` → `GET`, Convex `mutation` → `POST`/`PATCH`/`DELETE` per CRUD verb, Convex id arguments → path params, other arguments → JSON body.

#### Scenario: cv.getVisibleCV maps to GET /api/v1/cv
- **Given** the Convex function at `~/Desktop/portfolio-forever/convex/cv.ts:7-34`
- **When** a client calls `GET /api/v1/cv`
- **Then** the response is HTTP 200 with JSON body `{ profile, entries, languages, sections }`
- **And** each list is filtered to `visible=true`
- **And** each list is sorted by `order` ascending

#### Scenario: cv.createEntry maps to POST /api/v1/cv/entries
- **Given** an empty `cv_entries` table
- **When** a client calls `POST /api/v1/cv/entries` with a valid `CvEntryCreate` body
- **Then** the response is HTTP 201 with the created row including a UUID
- **And** `GET /api/v1/cv/entries/:id` returns the same row

#### Scenario: cv.toggleVisibility maps to POST /api/v1/cv/entries/:id/toggle
- **Given** a `cv_entries` row with `visible=true`
- **When** a client calls `POST /api/v1/cv/entries/:id/toggle`
- **Then** the response is HTTP 200 and the stored row has `visible=false`

### Requirement: Zero NOT_IMPLEMENTED stubs remain in the ported surface
After this change, no handler in `backend/src/routes/` SHALL return `StatusCode::NOT_IMPLEMENTED`, and no file in that directory MUST contain a `// TODO` comment related to Convex parity.

#### Scenario: grep finds zero stubs
- **Given** the routes module
- **When** `rg 'NOT_IMPLEMENTED|TODO' backend/src/routes` runs
- **Then** exit code is non-zero (no matches)

### Requirement: New route modules exist for every missing section
13 new route files (`works`, `talks`, `likes`, `gallery`, `gifts`, `labs`, `minor`, `academia`, `blog`, `pages`, `github`, `feature_flags`, `admin_history`) SHALL exist and MUST be merged into `build_router`.

#### Scenario: every section responds on its own prefix
- **Given** the server is running
- **When** `GET /api/v1/{works,talks,likes,gallery,gifts,labs,minor,academia,blog,pages,github,feature-flags,admin-history}` each receive a request
- **Then** none returns HTTP 404 or 501
- **And** the OpenAPI-style route list in `backend/src/main.rs::build_router` includes each router

#### Scenario: blog_posts getBySlug maps to path param
- **Given** `~/Desktop/portfolio-forever/convex/blog.ts` exposes `getBySlug({ slug })`
- **When** a client calls `GET /api/v1/blog/:slug`
- **Then** the handler queries `blog_posts` by the `slug` column using the `by_slug` index
