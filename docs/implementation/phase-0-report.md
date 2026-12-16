# Security Hub Phase 0 implementation report

**16 December 2026 · Local review on `refactor/security-hub-foundation`**

**Handoff.** Phase 0 implementation and local verification are complete. Resume with the [Git state and checklist](#git-state-and-resuming-work). All work remains in this checkout. The index holds only the original moves, so it cannot reproduce the final app by itself. The next decision belongs to the owner.

## Executive summary

Security Hub now opens directly on Vuln Watch, the only implemented module. The Rust library, HTTP routes and React views have explicit ownership. The existing dashboard, watchlist, asset details and manual sync workflow remain available. The [architecture](../architecture.md) shows the boundaries and request flow.

The restructured server opened a database created by the original build without changing its logical contents. All three migrations, both dependency lockfiles and the historical review material are unchanged. Local verification passed 102 default Rust tests, 12 frontend tests and three separate live-feed tests. The existing RustSec warning for `chrono` remains open.

## Repository structure

The trees show source and documentation. Local configuration, databases, dependency directories and build outputs are excluded.

```text
Before · 8eb3bbf
├── core/{Cargo.toml,src/,tests/fixtures/}
├── server/{Cargo.toml,src/main.rs}
├── web/{src/,index.html,package*.json,tsconfig.json,vite.config.ts}
├── migrations/{001_init,002_osv_fields,003_merged_match_facts}.sql
├── docs/{REVIEW.md,audit.md,screenshots/,review-screenshots/}
├── .github/workflows/ci.yml
├── Cargo.toml, Cargo.lock, rust-toolchain.toml, .env.example, .gitignore
└── run.sh, stop.sh, README.md

After · local working tree
├── crates/vuln-watch/{Cargo.toml,src/,tests/fixtures/}
├── server/{Cargo.toml,src/main.rs,src/routes/{mod.rs,vuln_watch.rs}}
├── web/
│   ├── src/{app/,components/,lib/,modules/vuln-watch/}
│   ├── src/{main.tsx,index.css,test-setup.ts,vite-env.d.ts}
│   └── index.html, package*.json, tsconfig.json, vite.config.ts
├── migrations/{001_init,002_osv_fields,003_merged_match_facts}.sql
├── scripts/{run.sh,stop.sh,runtime.sh,test-launchers.sh}
├── docs/
│   ├── architecture.md, roadmap.md
│   ├── implementation/{phase-0-report.md,screenshots/}
│   └── modules/vuln-watch/{README.md,REVIEW.md,audit.md,screenshots/,review-screenshots/}
├── .github/workflows/ci.yml
├── Cargo.toml, Cargo.lock, rust-toolchain.toml, .env.example, .gitignore
├── run.sh, stop.sh
└── README.md, AGENTS.md, CONTRIBUTING.md, SECURITY.md
```

## Implementation inventory

### Moved files

The 49 original files below were relocated with `git mv`. Git may display a replacement or a split as additions and deletions when comparing the finished files.

| Original | Destination and edits |
| --- | --- |
| `core/Cargo.toml`, `core/src/{db,error,kev,lib,matcher,models,osv}.rs`, `core/tests/fixtures/*.json` | `crates/vuln-watch/` with the same internal layout. Updated repository metadata, the SQLx embed path in `db.rs` and a fixture comment in `kev.rs`. All seven JSON fixtures are unchanged. |
| `web/src/{App.tsx,App.test.tsx}` | `web/src/app/` with the new header, module hook and two extra shell tests |
| `web/src/{AssetDetail,Dashboard,Dashboard.test,MatchTable,MatchTable.test,Watchlist,Watchlist.test}.tsx`, `web/src/api.ts` and `web/src/test-utils.tsx` | `web/src/modules/vuln-watch/` with updated imports, mocks and transport boundaries. The Dashboard and Watchlist test files are byte-identical. |
| `web/src/ui.tsx` and `web/src/format.ts` | `web/src/components/ui.tsx` and `web/src/lib/format.ts`. Advisory-specific presentation moved to the module. |
| `run.sh` and `stop.sh` | `scripts/` with physical root resolution, locked builds, more precise cleanup and consistent bind parsing |
| `README.md` | [Vuln Watch guide](../modules/vuln-watch/README.md) with module context, repaired paths and corrections to the existing documented behavior |
| `docs/{REVIEW.md,audit.md,screenshots/,review-screenshots/}` | `docs/modules/vuln-watch/`. Both historical reports and all 16 images are unchanged. Their findings refer to their original revisions. |

### Created files and in-place edits

| Area | Created or replaced | Modified in place |
| --- | --- | --- |
| Server | `server/src/routes/{mod.rs,vuln_watch.rs}` | `Cargo.toml`, `server/Cargo.toml`, `server/src/main.rs` |
| Web | Under `web/src/`, `app/providers.tsx`, `components/ThemeToggle.tsx`, `lib/http.ts`, `modules/vuln-watch/{advisory.tsx,api.test.ts,useVulnWatch.ts}` | `web/index.html`, `web/package.json`, `web/src/main.tsx` |
| Operations | Root `run.sh` and `stop.sh` wrappers, `scripts/runtime.sh` and `scripts/test-launchers.sh` | `.github/workflows/ci.yml` |
| Documentation | Root `README.md`, `AGENTS.md`, `CONTRIBUTING.md` and `SECURITY.md`, `docs/{architecture.md,roadmap.md}`, this report and [desktop](screenshots/phase-0-dashboard.png) and [mobile](screenshots/phase-0-mobile.png) Phase 0 captures | Moved guide as described above |

No source, tests, migrations or historical records were discarded. The obsolete unlocked `npm install` fallback was removed so a failed `npm ci` stops startup with a clear error. The example environment, ignore rules, toolchain, TypeScript and Vite configuration, stylesheet, test setup and lockfiles needed no edits.

## Architectural decisions

- **One server and one database.** Retain `vulnwatch-core`, `vulnwatch-server` and `vulnwatch-web` identifiers to preserve Cargo imports, binary paths, scripts and lockfiles. The domain crate owns SQLx, feeds and matching. It has no dependency on Axum or React. Root migrations still form a single history.
- **HTTP policy stays in the server.** `main.rs` owns configuration, state, signals and full-router tests. `routes/mod.rs` composes the router and defines shared policy. `routes/vuln_watch.rs` owns path registration, request extraction, error translation and the sync timeout exception. Clients keep the existing `/api` paths.
- **One working landing page.** The shell selects dashboard, watchlist or asset detail by state. The module hook stays mounted across navigation, preserving sync feedback. The app provider maintains the query cache. Theme storage retains `vulnwatch-theme`. Planned modules are listed in the [roadmap](../roadmap.md) without inactive controls.
- **Small shared surface.** Only HTTP transport, generic display helpers and reusable UI moved to common web directories. The extra shell library shares bind parsing and Vite worker identification between launchers. Its companion test uses private service stubs. No additional crate, router library, dependency or service was introduced.

## Verification results

Local environment on Arch Linux used Rust and Cargo 1.100.1, cargo-audit 0.23.0, Node 24.23.0, npm 11.21.3, Bash 5.3.20 and ShellCheck 0.12.0. Rust commands ran from the root. Baseline npm commands ran in a fresh export of `HEAD:web` to protect the existing installation. Final npm commands ran in `web/`.

| Command or check | Baseline | Final | Status |
| --- | --- | --- | --- |
| `cargo fmt --check` | Clean | Clean | Pass |
| `cargo check --locked --workspace` | Compiled | Compiled | Pass |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | Clean | Clean | Pass |
| `cargo build --locked -p vulnwatch-server` | Built reference binary | Debug launcher built server | Pass |
| `cargo build --locked --workspace` and `cargo build --locked --release -p vulnwatch-server` | Separate builds not run | Both built | Pass |
| `cargo test --locked --workspace` | 83 domain + 17 server, 3 live ignored | 83 domain + 19 server, 3 live ignored | Pass |
| `cargo test --locked --workspace -- --ignored live` | Excluded | 3 passed | Pass |
| `cargo audit` | 253 dependencies, one warning | Same dependency count and warning | Pass with warning |
| `npm ci` | 111 installed | 111 installed | Pass |
| `npm test` | 8 passed in 4 files | 12 passed in 5 files | Pass |
| `npm run typecheck` | Clean | Clean | Pass |
| `npm run build` | Built | Built with production CSP | Pass |
| `npm audit` | 0 vulnerabilities | 0 vulnerabilities | Pass |
| `bash -n` on each of `run.sh` and `stop.sh` | Clean | Clean | Pass |
| `bash -n` on each of `scripts/{run,stop,runtime,test-launchers}.sh` | Absent | Clean | Pass |
| `shellcheck -x` on launchers and helpers | Original two clean | All six clean | Pass |
| `./scripts/test-launchers.sh` | Absent | Repeated from root and web working directories | Pass |
| `git diff --check`, plus `git diff --check HEAD` on the final tree | Clean | Clean | Pass |
| Isolated SQLite and HTTP comparison | Created reference data and responses | 3 checksums, full dump and 27 responses matched | Pass |
| Launcher and Chromium acceptance | No browser baseline run | Seven launcher scenarios, three browser runs | Pass |
| GitHub Actions | No dispatch | Workflow parsed and commands checked locally | Hosted run unverified |

**Baseline failures and retries.** The restricted environment initially denied a loopback socket in a mock-feed test, prevented locking the RustSec cache and failed to resolve the npm audit endpoint. Approved retries passed before restructuring. These were environment failures. No baseline application test remained broken. Both RustSec scans reported [RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543.html) for unmaintained `chrono 0.4.45`. The advisory lists no fixed upgrade. No ignore rule or dependency change was applied.

**Clean-source check.** An isolated export of the final source started without `.env`, a database, `target/` or `node_modules/`. The launcher help and smoke test, `npm ci --offline`, all 12 UI tests, the production build and `cargo check --offline --locked --workspace` succeeded using locally cached packages.

**Regression coverage.** Two additional server tests exercise Host rejection and preflights across module routes, and ignore/reopen transitions with history preservation. Four additional frontend tests cover shell navigation and counts, stale reports on 409, JSON sync requests, filters, cancellation and empty DELETE responses. An initial test assumed an exact combined accessible name for Watchlist and its count. The assertion now checks the button and visible count separately. ShellCheck also caught a pipeline race in the new test, which now checks captured output.

## Compatibility assessment

- **SQLite.** The original server migrated a temporary database. The test populated two assets, advisory facts, aliases, priorities and all four match states, including API-set acknowledged and ignored states. The new server reopened that file. Logical SQL dumps including `_sqlx_migrations` matched before and after. Each stored SQLx checksum matched its migration's SHA-384 digest. `PRAGMA integrity_check` returned `ok` and `foreign_key_check` returned no rows. Fresh SQLite creation and CRUD also passed. File hashes for the user's `.env`, database, WAL and shared-memory sidecar were unchanged. No test opened the user database through SQLite.
- **API.** Compared status codes, JSON values and `Allow` headers against the baseline binary, including filters, invalid input, forbidden status changes, Host checks, body limits and wrong methods. Both builds passed create, edit and delete on fresh IPv6 loopback databases and handled SIGTERM. Router and matcher tests exercise deduplication, KEV priority, transactional updates and failure retention. See the [existing API contract](../modules/vuln-watch/README.md#api).
- **Launchers.** Exercised `./run.sh`, `./run.sh dev`, `./run.sh prod`, `./stop.sh` and direct script execution from outside the checkout. Covered a path with spaces, custom `CARGO_TARGET_DIR`, missing configuration, quoted IPv6 with CRLF and duplicate entries, exported overrides, default `sqlite://vulnwatch.db`, custom database paths, duplicate starts, proxy routing, Ctrl+C, repeated stops and orphan recovery. Both ports closed and unrelated test processes survived. Other manually launched processes must be stopped separately.
- **Browser.** Playwright drove Chromium 159 against real Vite dev and preview servers. Checked branding, keyboard navigation, loading, empty and retry states, desktop and mobile CRUD, text escaping, dashboard, watchlist, detail, filtering, advisory expansion, links, priority, acknowledge/ignore/reopen and fixed history. Checked theme persistence and page widths 1440, 1024, 768, 640, 390, 360 and 320 px. No page overflow or unexpected console, page, CSP or HTTP errors appeared. One deliberately injected 400 exercised retry.
- **Live feeds.** Kept network checks separate. The three ignored tests covered KEV retrieval, OSV lookup and repeat sync. A production browser run synced only the public `npm` sample `lodash@4.17.20`. It returned four new matches with no feed warning, and a simultaneous request returned 409. Feed counts can change. The two current screenshots use this sample.

## Security assessment

The second review compared the original and relocated handlers, middleware order, SQL paths and feed controls. No service, outbound destination or authentication boundary was added.

| Boundary | Evidence |
| --- | --- |
| Local HTTP | Loopback defaults, IPv4 and IPv6 Host checks with the listener port, missing and foreign Host rejection, JSON enforcement, 16 KiB extractor limits, non-sync 30-second timeout and generic errors retained. Tests include 408, 413 and rejected cross-origin preflights. |
| Browser | Relative requests, proxy Host rewriting, no permissive CORS, self-hosted assets, production CSP and literal advisory text. Verified direct and proxied responses for a foreign Origin. |
| Data and feeds | Unchanged bound queries, foreign keys, transactions and migrations. Unchanged HTTPS-only client, redirect and timeout bounds, streaming and pagination caps, sync mutex, failed-query retention, KEV fallback and status rules. The [security policy](../../SECURITY.md) lists limits. |
| Processes | Review found a possible surviving worker after Vite exited, overly broad Node identification and incorrect IPv6 port reporting. Cleanup now checks the checkout, launcher arguments or tagged service PID, Vite entry point and private worker session. Tests include a worker whose leader exits first and a similar unrelated Node process. Open ports alone never authorize a signal. |
| Supply chain | Both lockfiles match the baseline. CI keeps `contents: read` and all existing checks, adds workspace and launcher checks, and keys the Cargo cache on workspace manifests. Environment files, database sidecars and generated builds remain excluded. |

## Git state and resuming work

- Starting branch `main` tracked `origin/main`. The initial working tree was clean. The 15-commit history and [Security Hub remote](https://github.com/hrishi25-spec/Security-Hub) are unchanged.
- Current local branch is `refactor/security-hub-foundation`. Starting commit and current HEAD are both `8eb3bbf6b92f99450438c462c1aa7bfaaf788515`. The SSH remote remains `git@github.com:hrishi25-spec/Security-Hub.git`.
- The implementation is local and uncommitted. The index records 49 exact moves. Of those, 32 remain unchanged and 17 have further unstaged edits. Seven other paths have unstaged edits. The 21 untracked files include the new root README, both wrappers, all new routing files and this report.
- The full source comparison covers 69 original files and 90 final files. The combined diff has 78 changed paths, 2,508 inserted lines and 1,754 deleted lines. It includes the untracked additions. A temporary binary patch applied cleanly to a second export of HEAD and reproduced every final source file, image and executable flag. This check left the actual index untouched.
- Existing ignored local configuration, SQLite files, agent files and developer caches were preserved. No commit, push, fetch from the project remote, pull request, merge, remote change or history rewrite occurred.

### Resume checklist

1. Read [AGENTS.md](../../AGENTS.md), this report and the latest user instructions. Open the existing checkout and compare the following read-only output to the checkpoint. Preserve any newer user changes. Do not switch branches, reset the tree, repeat the moves, reinitialize SQLite or overwrite `.env`.

   ```sh
   git branch --show-current
   git rev-parse HEAD
   git status --short --branch --untracked-files=all
   git diff --cached --stat
   git diff --stat
   git ls-files --others --exclude-standard
   ```

2. If the checkpoint matches, no implementation tasks remain. The final review covered staged moves, unstaged edits and untracked additions. Local link and image checks, byte comparison of 28 original migrations, fixtures and historical files, and whitespace and ignore checks passed. No temporary test directory is required to resume.
3. If the owner requests a revision, inspect just the affected files and run the relevant [verification commands](../../CONTRIBUTING.md#checks-before-review). Use fresh synthetic data for integration checks. Update this report if the results change. Repeat live calls only when necessary.
4. **Pending owner decision.** Leave the branch as-is until explicitly authorized to commit, push, open a pull request or merge. If a commit is later authorized, review the complete file inventory above before staging any coherent group. Never commit the current move-only index in isolation. Hosted CI is pending a separately authorized remote operation. Phase 2 requires a separate request.

## Remaining work and limitations

- No unresolved local implementation blocker. Hosted Actions and its Node 22 environment were not run. The local YAML, Bash and job paths were checked. Browser coverage used headless Chromium, with desktop auto-open deliberately disabled. Other browser engines and desktop integration remain unverified.
- Track the existing `chrono` warning separately. The locked jsdom test stack requires a newer Node patch than the launcher minimum. See [development requirements](../../CONTRIBUTING.md#development-environment).
- The unauthenticated API assumes a trusted local machine. Explicit off-loopback configuration still warns and must be avoided. Production CSP is build-only. Process checks assume Linux `/proc` and a trusted user account. Feed behavior and the compatibility fixture cannot establish coverage for every external record or existing database.
- The next proposed development work is [Phase 2 automatic inventory](../roadmap.md#next-development-work). Keep opt-in source adapters and reconciliation close to Vuln Watch. Validate distribution-to-upstream mappings and version changes with fixtures before any feed disclosure. None of that functionality has been added.

## Proposed commits

These are suggestions for a later authorized review. No commits were created.

1. `refactor: move Vuln Watch into the workspace and isolate HTTP routes`
2. `refactor: organize Vuln Watch views, transport and tests`
3. `feat: introduce the Security Hub shell and retain Vuln Watch navigation`
4. `chore: preserve local launch commands and exercise them in CI`
5. `docs: document Security Hub architecture, compatibility and roadmap`
