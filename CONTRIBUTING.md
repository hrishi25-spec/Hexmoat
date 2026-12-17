# Contributing to Hexmoat

Start with [the project](https://github.com/hrishi25-spec/Hexmoat), [architecture](docs/architecture.md), [security policy](SECURITY.md) and [roadmap](docs/roadmap.md). Keep each change small enough to review and reverse. A roadmap item needs its own agreed scope before implementation.

## Development environment

- Use Linux with Bash, `/proc`, Git, GNU core utilities, curl and a native build toolchain. On Arch Linux, `base-devel` covers common build tools. Have CMake and a C compiler available for native dependencies. `ss` and `setsid` are useful for the launchers.
- Use rustup with the toolchain and components in [rust-toolchain.toml](rust-toolchain.toml). Check `rustc --version`, `cargo fmt --version` and `cargo clippy --version` from the root. Use cargo-audit for RustSec checks.
- Use Node.js with npm. The launcher and Vite accept `^20.19.0 || >=22.12.0`. The locked Vitest and jsdom stack requires `^22.22.2 || ^24.15.0 || >=26.0.0` for testing. CI uses Node 22. Keep [Cargo.lock](Cargo.lock) and [package-lock.json](web/package-lock.json) under version control.

## Build and run

```sh
cargo build --locked --workspace
(cd web && npm ci && npm run build)
./run.sh dev
```

`./run.sh` and `./run.sh prod` use the release profile and preview the production build on localhost port 4173. Dev uses port 5173. Stop with Ctrl+C or `./stop.sh`. The launchers resolve paths from this checkout. They create `.env` from `.env.example` only if absent. Keep both listeners local.

For separate processes, start `cargo run --locked -p vulnwatch-server` from the root and run `npm run dev` in `web/`. For a custom backend port, supply the corresponding loopback `VITE_API_TARGET` to the standalone Vite command. Stop manually launched processes in their own terminals. The stop script targets launcher-owned processes.

When testing changes manually, isolate the database before starting the app.

```sh
test_dir=$(mktemp -d)
DATABASE_URL="sqlite://$test_dir/check.db" BIND_ADDR=127.0.0.1:3100 ./run.sh dev
```

Use only synthetic assets. Check the resolved database path in the startup log before making changes.

Never point a test, migration check or verification command at the user's existing `vulnwatch.db`, even read-only. Opening it can checkpoint the WAL and remove its sidecars when the connection closes. If compatibility with real data must be checked, first stop anything using it and copy the database **and** any `-wal`/`-shm` files into a private temporary directory, then run every command against that snapshot. Do not reconstruct or delete the original sidecars. Prefer synthetic fixtures for deterministic tests.

## Where changes belong

- Domain behavior and fixtures go in `crates/vuln-watch/`. HTTP contracts belong in `server/src/routes/vuln_watch.rs`. Keep common HTTP policy in `server/src/routes/mod.rs`.
- Put navigation and providers in `web/src/app/`. Keep module views, operations, types and their tests in `web/src/modules/vuln-watch/`. Shared components and utilities must not import module business logic.
- Keep React state scoped to the UI it controls. Reuse the query cache and abort signals. Use semantic colors from `index.css`, accessible controls and safe text rendering. Check desktop, narrow screens and both themes.
- Put brand assets in `docs/brand/` following its [guidelines](docs/brand/BRAND_GUIDELINES.md), and app-served icons in `web/public/`. Do not redraw the Keep, recolour the gate or load fonts from a third-party host.
- Keep implementations in `scripts/` and root commands compatible. Document changed workflows and API behavior in the same change. Keep historical reviews tied to their original revisions.

## Checks before review

Run `cargo fmt --all` when editing Rust. Follow the existing TypeScript and shell style. Keep strict compiler settings and all regression tests enabled.

```sh
cargo fmt --check
cargo check --locked --workspace
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo audit
(cd web && npm ci && npm test && npm run typecheck && npm run build && npm audit)
for script in run.sh stop.sh scripts/*.sh; do
  bash -n "$script" || exit 1
done
shellcheck -x run.sh stop.sh scripts/*.sh
./scripts/test-launchers.sh
git diff --check HEAD
```

The default test suite uses fixtures and isolated databases. A mock feed test binds a loopback socket. With network access, run `cargo test --locked -p vulnwatch-core -- --ignored live` separately to exercise CISA and OSV with the built-in public sample. Keep live results separate from deterministic test evidence.

## Migrations and security review

Preserve existing `migrations/*.sql` bytes and ordering. Append a new numbered migration for a schema change. Test both a fresh database and an isolated prior version, including migration checksums, foreign keys, user statuses and rollback on failure. Never edit `_sqlx_migrations` to force a test to pass.

Follow [SECURITY.md](SECURITY.md). Check the actual API and UI together for contract changes. Exercise Host, Content-Type, request limits, failure handling and shutdown when changing routing or scripts. Review dependency changes and explain lockfile differences. Never include secrets, local databases, logs or build outputs.

## Branches and review

Inspect `git status` first. Branch from the intended base with a descriptive name such as `refactor/hexmoat-rebrand`, `fix/…` or `feat/…`. Preserve other contributors' changes and existing history. Avoid unrelated cleanup.

Provide a short change summary, affected contracts and trust boundaries, checks with outcomes, known limitations and any migration steps. Include sanitized before/after captures for visible changes. Request review of security-sensitive code and data migrations before integration. Resolve regressions or explicitly report unverified checks.
