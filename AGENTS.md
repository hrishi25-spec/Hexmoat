# Hexmoat agent instructions

[Hexmoat](https://github.com/hrishi25-spec/Hexmoat) is a local-first modular monolith for personal defensive security. Vuln Watch is the only implemented module. Asset Intelligence, Threat Intelligence, Attack Surface Monitoring, Risk & Posture and Security Reporting are [planned](docs/roadmap.md). Implement only the requested scope.

## Before changes

- Read applicable instructions and inspect the code, tests, branch, HEAD and working tree. Trace the current behavior before editing. Preserve working features, user data and unrelated changes.
- Prefer small, reversible changes. Reuse existing tools and patterns. Avoid placeholder modules, speculative abstractions and dependency churn.
- Never commit, push, open a pull request or merge without explicit authorization. Do not rewrite history, change remotes or credentials, discard work or delete user files.

## Boundaries

- `crates/vuln-watch/` (`vulnwatch-core`) owns validation, matching, OSV and CISA KEV clients, SQLx and SQLite. Keep domain code independent of Axum and the UI.
- `server/` (`vulnwatch-server`) owns Tokio startup and shutdown, Axum policy in `src/routes/mod.rs` and Vuln Watch handlers in `src/routes/vuln_watch.rs`. Preserve the [API contract](docs/modules/vuln-watch/README.md#api).
- `web/` uses React, strict TypeScript, Vite, Tailwind CSS, TanStack Query and Vitest. Put navigation and providers in `src/app/`, views, typed requests and tests in `src/modules/vuln-watch/`, reusable UI in `src/components/` and shared transport and helpers in `src/lib/`. Respect query keys, cancellation, semantic colors, keyboard access, mobile layouts and both themes.
- Keep root `run.sh` and `stop.sh` compatible with `scripts/`. See [architecture](docs/architecture.md) for ownership and [CONTRIBUTING.md](CONTRIBUTING.md) for workflows.
- Brand assets and guidelines live in [`docs/brand/`](docs/brand/README.md); app icons and the favicon live in `web/public/`. Keep the Keep geometry, the copper gate and the approved palette intact, and self-host fonts only.

## Invariants

- Never weaken [security controls](SECURITY.md). The API has no authentication. Keep both listeners on loopback. Preserve IPv4/IPv6 Host validation, JSON enforcement, request limits, timeouts, generic errors, same-origin proxying and production CSP. No permissive CORS or raw HTML from feeds.
- Keep feed HTTPS, redirect, timeout, byte and page limits. Protect concurrent sync, previous good results on failure, user decisions and sync-only `fixed` transitions.
- Keep `DATABASE_URL` and the `sqlite://vulnwatch.db` default. Use parameterized SQL, transactions and foreign keys. Never edit, rename or reorder historical migrations. Append forward migrations under `migrations/` and test upgrades separately.
- Use temporary or in-memory databases and synthetic inputs for tests. Never open the user's existing database for testing or verification, even read-only: SQLite can checkpoint its WAL and remove the `-wal`/`-shm` sidecars when the last connection closes. Work only from an isolated, consistent snapshot in a private temporary directory, made while the app is stopped by copying the database together with its sidecars. Never reconstruct, restore or delete the user's WAL/SHM files. Keep secrets, `.env`, inventories, database files, logs and build output out of Git. Keep both lockfiles.

## Build, verify and finish

```sh
cargo build --locked --workspace
cargo fmt --check
cargo check --locked --workspace
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo audit
(cd web && npm ci && npm test && npm run typecheck && npm run build && npm audit)
./scripts/test-launchers.sh
git diff --check HEAD
```

- Run `./run.sh dev` for development or `./run.sh prod` for local preview with an isolated `DATABASE_URL`. Stop with Ctrl+C or `./stop.sh`. Check edited scripts with `bash -n` and ShellCheck. Keep live-feed tests separate from the default suite.
- Add tests for behavior changes, verify affected workflows and review the complete diff including untracked files. Keep documentation aligned with implementation and preserve historical records.
- Never silently ignore failures or fabricate test results. Report what changed, checks actually run, failures, blockers and unverified assumptions.
