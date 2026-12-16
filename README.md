# Security Hub

Security Hub is a local-first workspace for personal security monitoring and defensive research. Its first module, **Vuln Watch**, answers a practical question. Which advisories affect the exact package versions I use, and what should I review first?

Add a package in **Watchlist**, then select **Sync now** on the dashboard. Vuln Watch queries OSV, groups advisory aliases and uses CISA's Known Exploited Vulnerabilities (KEV) catalog to prioritize the results. Open a finding to see its aliases, severity, dates and available fixed versions. You can acknowledge, ignore or reopen a finding.

![Security Hub displaying Vuln Watch results for the public lodash sample](docs/implementation/screenshots/phase-0-dashboard.png)

The [mobile view](docs/implementation/screenshots/phase-0-mobile.png) and desktop capture above show the Phase 0 shell with a single sample package. Live results change over time. The [original dashboard](docs/modules/vuln-watch/screenshots/dashboard-dark.png), [watchlist](docs/modules/vuln-watch/screenshots/watchlist-light.png) and [asset detail](docs/modules/vuln-watch/screenshots/asset-detail-light.png) document the earlier Vuln Watch interface.

## What's available

| Module | Status | Purpose |
| --- | --- | --- |
| [Vuln Watch](docs/modules/vuln-watch/README.md) | Available | Manual watchlist, feed sync, prioritized advisories and status tracking |
| Mini SIEM | Planned | Local event review and detection |
| Network Monitor | Planned | Inventory and change monitoring on explicitly authorized networks |
| Phishing Analyzer | Planned | Defensive URL and email assessment |
| CTF Notebook | Planned | Private lab and research notes |
| Secure Share | Planned | Encrypted sharing with expiry |

The Vuln Watch MVP is complete. The [Phase 0 restructuring](docs/implementation/phase-0-report.md) gives the app a common shell and separates the first module. The proposed [roadmap](docs/roadmap.md) starts new development with opt-in software discovery.

## Run locally

Use Linux with Bash, Git, curl, a native Rust build environment, rustup and Node.js with npm. The [toolchain file](rust-toolchain.toml) pins Rust 1.100.1. Use Node 22.22.2 or later in the 22.x series, or Node 24.15.0 or later in the 24.x series, for the full test suite. See [development prerequisites](CONTRIBUTING.md#development-environment) for details.

For a fresh checkout, run these commands. If you already have a checkout, run `./run.sh` there and keep your original `.env` and database.

```sh
git clone https://github.com/hrishi25-spec/Security-Hub
cd Security-Hub
./run.sh
```

The launcher copies [`.env.example`](.env.example) only when `.env` is missing, builds the server, installs locked frontend dependencies as needed and opens the local preview when a desktop is available. No API key is required.

| Command | What it starts or stops |
| --- | --- |
| `./run.sh` or `./run.sh prod` | Release server and built UI at [localhost:4173](http://localhost:4173) |
| `./run.sh dev` | Debug server and hot-reloading UI at [localhost:5173](http://localhost:5173). Restart after Rust edits. |
| `./stop.sh` | Stops this checkout's launcher and its services. Ctrl+C also works in the launch terminal. |

The default API address is `127.0.0.1:3000`. For IPv6 loopback, set `BIND_ADDR=[::1]:3000`. Exported settings take precedence over `.env`. Both launch modes forward same-origin `/api` calls to the configured backend.

`DATABASE_URL=sqlite://vulnwatch.db` still points to `vulnwatch.db` in the repository root when launched by script. SQLx applies pending migrations on startup. **Check the logged path before syncing** if an existing watchlist looks empty. SQLite creates a new file when the configured path is missing.

## Architecture and stack

Security Hub is a modular monolith with one Rust server, one SQLite database and one React app. Vite serves the UI and proxies its API requests locally.

| Location | Responsibility |
| --- | --- |
| [`crates/vuln-watch/`](crates/vuln-watch/) | Rust models, validation, SQLx persistence, OSV and KEV clients, matching and priority |
| [`server/`](server/) | Tokio runtime, Axum routes, HTTP policy, startup and shutdown |
| [`web/src/app/`](web/src/app/) | React shell, view switching and TanStack Query provider |
| [`web/src/modules/vuln-watch/`](web/src/modules/vuln-watch/) | TypeScript views, module API and tests |
| [`web/src/components/`](web/src/components/) and [`web/src/lib/`](web/src/lib/) | Reusable UI with Tailwind CSS, formatting and HTTP helpers |
| [`migrations/`](migrations/) and [`scripts/`](scripts/) | Ordered SQL history and Linux launchers |

See [architecture](docs/architecture.md) and the [Vuln Watch API reference](docs/modules/vuln-watch/README.md#api) for contracts and data flow.

## Development and checks

Run the Rust commands at the repository root. `cargo audit` requires cargo-audit. The default tests use fixtures and temporary data, including a loopback mock server. Dependency installation and advisory audits need registry access.

```sh
cargo fmt --check
cargo check --locked --workspace
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo audit
(cd web && npm ci && npm test && npm run typecheck && npm run build && npm audit)
```

The [contribution guide](CONTRIBUTING.md) covers separate server and UI commands, live-feed tests, migration rules and review expectations.

## Security and limits

- **Keep both listeners on loopback.** The API has no authentication. Other local processes can read and change data. Never expose the API or Vite to the public internet or a shared network. Read [SECURITY.md](SECURITY.md) before changing deployment or reporting an issue.
- Sync sends watched package names, ecosystems and versions to OSV over HTTPS. The backend downloads CISA KEV. Notes and local status choices stay in SQLite. The database has no application-level encryption.
- Watchlists are manual and require exact versions for npm, PyPI, crates.io or Go. Feed coverage varies. An empty list alone cannot establish that software is safe.
- Sync is sequential and user-triggered. A failed OSV query preserves previous findings for that asset. Only sync can set or clear `fixed`. Review [module limitations](docs/modules/vuln-watch/README.md#known-limitations) before interpreting changes.
