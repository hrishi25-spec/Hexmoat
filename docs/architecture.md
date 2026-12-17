# Hexmoat architecture

Hexmoat runs one Rust API and one React application on a trusted workstation. The Rust server links the domain code directly. Vite serves the development UI or previews the built assets, and both modes proxy `/api`. SQLite is the only application datastore.

## Request path

```mermaid
flowchart LR
    subgraph Local["Local workstation"]
        UI["Browser · Hexmoat shell"] -->|"relative /api requests"| Vite["Vite dev or preview"]
        Vite -->|"loopback HTTP"| Policy["Axum guards"]
        Policy --> Routes["Vuln Watch handlers"]
        Routes --> Module["vulnwatch-core"]
        Module -->|"SQLx"| DB[("SQLite · vulnwatch.db")]
    end
    Module -->|"HTTPS catalog download"| KEV["CISA KEV"]
    Module -->|"HTTPS package queries"| OSV["OSV.dev"]
```

A browser uses one origin. The proxy changes the upstream Host header to the backend host and port. Production assets include a restrictive CSP before the scripts and styles. The development server uses hot module replacement and omits that build-only policy. Serving `web/dist` alone leaves the relative API paths without a backend.

## Presentation and brand

The visual identity is a presentation layer, not an architectural boundary. [`docs/brand/`](brand/README.md) holds the official guidelines, design tokens, outlined logo lockups, banners, icons and font licence notices. The React app self-hosts the approved fonts through pinned `@fontsource-variable` packages and maps the Hexmoat palette onto the existing semantic Tailwind tokens in `web/src/index.css`. The shell renders the Keep symbol inline and keeps the wordmark as text. `web/public/` holds the favicon and touch icon. No runtime request reaches an external font or asset host, and the production CSP keeps `font-src 'self'` and `img-src 'self' data:`.

## Ownership and dependencies

| Code | Owns | Depends on |
| --- | --- | --- |
| [`server/src/main.rs`](../server/src/main.rs) | Configuration, shared pool/client handles, sync lock, listener, signals and full-router tests | Tokio, Axum and Vuln Watch initialization |
| [`server/src/routes/mod.rs`](../server/src/routes/mod.rs) | Router composition, Host checks, JSON guard, error normalization and request limits | Server state and route modules |
| [`server/src/routes/vuln_watch.rs`](../server/src/routes/vuln_watch.rs) | Methods and paths, request extraction, error mapping, sync concurrency and timeout exception | Shared HTTP policy and `vulnwatch-core` |
| [`crates/vuln-watch/src/`](../crates/vuln-watch/src/) | Validation, assets, advisories, aliases, matches, KEV catalog and sync rules | SQLx, SQLite, reqwest and library dependencies. No Axum or UI imports. |
| [`web/src/app/`](../web/src/app/) | View selection, persistent navigation, query provider and retry policy | Module views, module hook and shared UI |
| [`web/src/modules/vuln-watch/`](../web/src/modules/vuln-watch/) | Dashboard, watchlist, details, badges, advisory presentation, sync state, wire types, operations and tests | Shared components, HTTP and formatting helpers |
| [`web/src/components/`](../web/src/components/) and [`web/src/lib/`](../web/src/lib/) | Theme, icons, loading and error states, date and string formatting, JSON transport and HTTP errors | Browser, React and general-purpose utilities |

The app imports modules. A module can use shared code, and shared code must stay independent of modules. `main.tsx` applies the existing `vulnwatch-theme` preference before mounting React. The shell calls `useVulnWatch` once so a pending sync, its report and errors survive view changes. Asset detail takes an ID and reads the current asset from the query cache. Network operations use the existing `assets` and `matches` query keys, including per-asset and status filters.

## HTTP compatibility

The [API reference](modules/vuln-watch/README.md#api) specifies request bodies, enums, response shapes and errors. There is no new path prefix.

| Methods | Path | Behavior |
| --- | --- | --- |
| GET, POST | `/api/assets` | List or create watched assets |
| PUT, DELETE | `/api/assets/{id}` | Replace an asset or delete it and its matches |
| GET | `/api/assets/{id}/matches` | Active matches for an existing asset |
| GET | `/api/matches` | Active by default. Optional `status` and `asset_id` filters. |
| PATCH | `/api/matches/{id}` | Set `new`, `acknowledged` or `ignored` on non-fixed matches |
| POST | `/api/sync` | Accept JSON, run one sync and return its report. A concurrent request gets 409. |

The Host allow-list uses the listener's actual port with `127.0.0.1`, `localhost` or `[::1]`. JSON extractors enforce a 16 KiB body cap. POST, PUT and PATCH require `application/json`, including sync. There is no CORS layer in Axum. A 30-second timeout covers non-sync routes. Errors retain their HTTP status and JSON `{"error":"…"}` envelope. Internal causes remain in local logs.

## Data and synchronization

Vuln Watch owns the existing tables. [Root migrations](../migrations/) form one ordered SQLx history embedded at compile time from `../../migrations` relative to the crate manifest. The server runs that history before listening. Preserve applied SQL bytes, version numbers, ordering and `_sqlx_migrations`. Changes require a new forward migration and an upgrade test on an isolated older database.

The launchers change to the repository root. The unchanged default `sqlite://vulnwatch.db` resolves there. A directly launched binary resolves relative paths from its working directory. SQLx enables foreign keys, WAL for file databases and a five-second busy timeout. In-memory tests use one connection. Match rows and aliases are read in a consistent transaction.

```mermaid
sequenceDiagram
    participant UI as Vuln Watch
    participant API as Axum
    participant Core as Matcher
    participant DB as SQLite
    UI->>API: POST /api/sync with JSON
    alt Sync already running
        API-->>UI: 409
    else Lock acquired
        API->>Core: Spawn sync with owned lock
        Core->>DB: Replace KEV only after a valid, nonempty refresh
        loop Each watched asset
            Core->>Core: Query OSV for the exact version and collect pages
            alt Complete result and unchanged asset
                Core->>DB: Apply merged findings in one transaction
            else Failed or incomplete query
                Core->>Core: Record failure and keep prior findings
            end
        end
        Core-->>API: Sync report
        API-->>UI: 200 with counts, errors and KEV warning
    end
```

An owned mutex guard stays with the spawned task across client disconnects. The lock applies within one server process. No background scheduler runs. The matcher rechecks the asset before applying results so an edit or deletion cannot attach stale findings. Failed KEV refreshes retain the previous catalog. OSV queries are sequential and bounded. A successful empty result can mark missing active findings fixed. Ignored findings retain that choice. A fixed finding that reappears becomes new.

Alias groups merge related records and prefer existing non-fixed representatives. KEV membership takes priority, followed by high or critical severity, an available fix, then low priority. The [module guide](modules/vuln-watch/README.md#known-limitations) explains limitations when a representative disappears.

## Trust boundaries

Trust the local account, machine and checkout. Anyone who can reach the unauthenticated API with an allowed Host can act as the user. Keep both ports on loopback. Treat feed data, browser input and database contents as untrusted. Validate assets, bind SQL values and render advisory text as React nodes. Keep the shared feed client HTTPS-only with rustls, bounded redirects, timeouts, byte caps and pagination limits. [SECURITY.md](../SECURITY.md) details the data leaving the machine and the checks required for changes.

## Extending the platform

1. Start automatic discovery inside Vuln Watch. Future importers can turn authorized pacman, AUR, Python, Node.js, Rust or SBOM observations into candidate package records. Keep source, distribution version and upstream identity distinct. Confirm ambiguous mappings before submitting coordinates to OSV. Preserve notes and status history when reconciling versions.
2. Give another implemented module its own domain crate, HTTP route file and frontend directory when it has working behavior. Register it before the common HTTP layers and add real navigation. A new module may use a distinct API namespace. Keep Vuln Watch clients compatible.
3. Extract shared inventory, scheduling or notification code only when real consumers agree on identity, lifecycle, failure semantics and ownership. Require a concrete second use, tests of the common contract and a migration plan if data moves. Keep shared code independent of its callers.

See the [roadmap](roadmap.md) for proposed sequencing. Discovery adapters, shared jobs and the other five modules have no runtime implementation in Phase 0.
