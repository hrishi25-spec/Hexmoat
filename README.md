<div align="center">

<img src="docs/brand/banners/github-readme.png" alt="Hexmoat: Hold the perimeter." width="100%">

Open-source cybersecurity intelligence and security posture management.

<sub>Brand artwork: Created with Grok.</sub>

[![CI](https://github.com/hrishi25-spec/Hexmoat/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/hrishi25-spec/Hexmoat/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/hrishi25-spec/Hexmoat?label=release)](https://github.com/hrishi25-spec/Hexmoat/releases)
[![License: Apache 2.0](https://img.shields.io/badge/license-Apache%202.0-blue.svg)](LICENSE)
![Rust](https://img.shields.io/badge/Rust-backend-CE422B?logo=rust&logoColor=white)
![React](https://img.shields.io/badge/React-frontend-149ECA?logo=react&logoColor=white)
![Local first](https://img.shields.io/badge/deployment-local--first-475569)

[Quick start](#run-locally) · [Features](#whats-available) · [Architecture](#architecture-and-stack) · [Roadmap](docs/roadmap.md) · [Brand](docs/brand/README.md) · [Security](SECURITY.md)

</div>

---

## Overview

Hexmoat brings personal security monitoring and defensive research into a single modular workspace. Its first working module, **Vuln Watch**, helps answer a practical question: which advisories affect the exact software versions I use, and what should I review first?

- **Version-aware vulnerability matching** using OSV for npm, PyPI, crates.io and Go packages.
- **Exploitation-aware prioritization** using the CISA Known Exploited Vulnerabilities (KEV) catalog.
- **Actionable findings** with advisory aliases, severity, dates, available fixed versions and persistent review statuses.
- **Local-first operation** with SQLite persistence, a responsive dashboard and no required API key.

Add a package in the Watchlist, select **Sync now**, and review prioritized findings. Inventory and synchronization are currently manual; automatic discovery and scheduled scans are planned.

## Interface

![Hexmoat dashboard in the light theme showing Vuln Watch findings for a public sample package](docs/implementation/screenshots/phase-0.5-dashboard-light.png)

<details>
<summary>Dark theme, watchlist, asset detail and mobile views</summary>

<p align="center">
  <img src="docs/implementation/screenshots/phase-0.5-dashboard-dark.png" alt="Hexmoat dashboard in the dark theme" width="720">
</p>

| Watchlist | Asset detail |
| --- | --- |
| <img alt="Hexmoat watchlist" src="docs/implementation/screenshots/phase-0.5-watchlist-light.png"> | <img alt="Hexmoat asset detail" src="docs/implementation/screenshots/phase-0.5-asset-detail-light.png"> |

| Mobile, light | Mobile, dark |
| --- | --- |
| <img alt="Hexmoat on a mobile screen in the light theme" src="docs/implementation/screenshots/phase-0.5-mobile-light.png" width="320"> | <img alt="Hexmoat on a mobile screen in the dark theme" src="docs/implementation/screenshots/phase-0.5-mobile-dark.png" width="320"> |

</details>

Screenshots show sample data; live advisory results change over time. The Phase 0 captures remain in the [Phase 0 report](docs/implementation/phase-0-report.md).

## What's available

| Module | Status | Purpose |
| --- | --- | --- |
| [Vuln Watch](docs/modules/vuln-watch/README.md) | Available | Manual watchlist, feed sync, prioritized advisories and status tracking |
| Asset Intelligence | Planned | Software inventory and asset discovery |
| Threat Intelligence | Planned | Advisory, exploitation and threat-context enrichment |
| Attack Surface Monitoring | Planned | Inventory and change monitoring on explicitly authorized networks |
| Risk & Posture | Planned | Shared risk model, prioritization and posture views |
| Security Reporting | Planned | Reports and a unified security dashboard |

CTF Notebook and Secure Share are not part of the current product scope. Only Vuln Watch runs today; the other modules are documentation-only roadmap entries with no inactive controls in the app.

The Vuln Watch MVP is complete. The [Phase 0 restructuring](docs/implementation/phase-0-report.md) gave the app a common shell and separated the first module. [Phase 0.5](docs/implementation/phase-0.5-report.md) integrated the official Hexmoat identity without changing module scope or architecture.

## Run locally

Use Linux with Bash, Git, curl, a native Rust build environment, rustup and Node.js with npm. The [toolchain file](rust-toolchain.toml) pins Rust 1.100.1. Use Node 22.22.2 or later in the 22.x series, or Node 24.15.0 or later in the 24.x series, for the full test suite. See [development prerequisites](CONTRIBUTING.md#development-environment) for details.

For a fresh checkout, run these commands. If you already have a checkout, run `./run.sh` there and keep your original `.env` and database.

```sh
git clone git@github.com:hrishi25-spec/Hexmoat.git
cd Hexmoat
./run.sh
```

The launcher copies [`.env.example`](.env.example) only when `.env` is missing, builds the server, installs locked frontend dependencies as needed and opens the local preview when a desktop is available. No API key is required.

| Command | What it starts or stops |
| --- | --- |
| `./run.sh` or `./run.sh prod` | Release server and built UI at [localhost:4173](http://localhost:4173) |
| `./run.sh dev` | Debug server and hot-reloading UI at [localhost:5173](http://localhost:5173). Restart after Rust edits. |
| `./stop.sh` | Stops this checkout's launcher and its services. Ctrl+C also works in the launch terminal. |

The default API address is `127.0.0.1:3000`. For IPv6 loopback, set `BIND_ADDR=[::1]:3000`. Exported settings take precedence over `.env`. Both launch modes forward same-origin `/api` calls to the configured backend.

`DATABASE_URL=sqlite://vulnwatch.db` still points to `vulnwatch.db` in the repository root when launched by script. The database filename and environment keys are compatibility identifiers and did not change with the brand. SQLx applies pending migrations on startup. **Check the logged path before syncing** if an existing watchlist looks empty. SQLite creates a new file when the configured path is missing.

## Architecture and stack

Hexmoat is a modular monolith with one Rust server, one SQLite database and one React app. Vite serves the UI and proxies its API requests locally.

| Location | Responsibility |
| --- | --- |
| [`crates/vuln-watch/`](crates/vuln-watch/) | Rust models, validation, SQLx persistence, OSV and KEV clients, matching and priority |
| [`server/`](server/) | Tokio runtime, Axum routes, HTTP policy, startup and shutdown |
| [`web/src/app/`](web/src/app/) | React shell, view switching and TanStack Query provider |
| [`web/src/modules/vuln-watch/`](web/src/modules/vuln-watch/) | TypeScript views, module API and tests |
| [`web/src/components/`](web/src/components/) and [`web/src/lib/`](web/src/lib/) | Reusable UI with Tailwind CSS, formatting and HTTP helpers |
| [`docs/brand/`](docs/brand/) and [`web/public/`](web/public/) | Official identity assets, guidelines and app icons |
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

## Project documentation

| Resource | Description |
| --- | --- |
| [Architecture](docs/architecture.md) | Module boundaries and data flow |
| [Roadmap](docs/roadmap.md) | Product ecosystem and planned development phases |
| [Brand](docs/brand/README.md) | Identity guidelines, tokens, logo files and font notices |
| [Brand and trademark policy](TRADEMARKS.md) | Permitted brand use, artwork provenance and third-party rights |
| [Vuln Watch guide](docs/modules/vuln-watch/README.md) | Detailed usage, API and limitations |
| [Phase 0 report](docs/implementation/phase-0-report.md) | Restructuring and verification evidence |
| [Phase 0.5 report](docs/implementation/phase-0.5-report.md) | Rebranding, visual identity and verification evidence |
| [Contributing](CONTRIBUTING.md) | Development and review workflow |
| [Security policy](SECURITY.md) | Deployment boundaries and reporting guidance |

## Project status

Hexmoat is under active development. Only Vuln Watch is currently implemented. This project is a personal defensive security tool, not a substitute for comprehensive enterprise security monitoring. See the [release history](https://github.com/hrishi25-spec/Hexmoat/releases) for published milestones.

## License

Hexmoat software is licensed under the [Apache License, Version 2.0](LICENSE). See the [brand and trademark policy](TRADEMARKS.md) for use of the Hexmoat identity and [NOTICE](NOTICE) for attribution. Third-party dependencies, fonts and assets remain subject to their respective licenses; see [brand font notices](docs/brand/fonts/) for the self-hosted typefaces.
