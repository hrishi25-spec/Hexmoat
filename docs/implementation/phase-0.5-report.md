# Hexmoat Phase 0.5 implementation report

**17 December 2026 · Local review on `refactor/hexmoat-rebrand` at `b47ee1921520410ebb552b5e180db60190179f0a`**

**Handoff.** Phase 0.5 is implemented and verified locally. An independent review accepted the architecture, brand identity and scope conditionally and requested five corrections; all five are addressed in this revision. Nothing is committed: the branch, history and remote are unchanged, and the working tree holds the complete change set for owner review. This report records what changed, what was actually executed, what could not be verified, and how to roll back.

## Executive summary

The project is now branded as **Hexmoat** with the tagline **Hold the perimeter.** and the official **Keep** identity. User-facing names, repository URLs, the README, architecture, roadmap, agent/contributor/security policies, package descriptions, page title, favicon, launcher messages and the app shell were updated. The application now uses the approved typefaces and palette while keeping both themes, theme persistence, the dashboard, watchlist, asset detail and the manual sync workflow.

The architecture is unchanged. No Rust logic, route, migration, database filename, environment variable or storage key was renamed or rewritten. Only comments and one startup log line changed in Rust. The only dependency change is typography: `@fontsource-variable/inter` was replaced by pinned `@fontsource-variable/space-grotesk` and `@fontsource-variable/plus-jakarta-sans` (both 5.3.1). The production CSP was not modified.

All deterministic checks passed, both themes scored 1.0 for Lighthouse accessibility and best practices, and a real manual sync produced nine matches with no asset failures. Two pre-existing/unrelated matters remain open: the RustSec `chrono` unmaintained warning and hosted CI not being run. One process note is recorded honestly under [Outstanding issues](#outstanding-issues): the read-only database compatibility copy caused SQLite to checkpoint the existing WAL into the main database file. Logical contents were preserved and verified identical; the correction pass made no further database access.

## Independent review corrections

The independent review accepted the architecture, brand identity and implementation scope. It requested five corrections, which were applied on the same branch:

| # | Finding | Resolution | Evidence |
| --- | --- | --- | --- |
| 1 | Hover accent contrast was 3.59:1 (light) and 4.47:1 (dark) | Hover and active now use existing palette tokens: Ink background with Parchment text in light (14.69:1), Copper-deep with Parchment in dark (6.54:1). Both accent buttons set hover and active foreground tokens | Real browser matrix for Dashboard and Watchlist, both themes, all ≥ 6.54:1; [`theme-contrast.test.ts`](../../web/src/theme-contrast.test.ts) adds 8 assertions |
| 2 | Database verification checkpointed the original WAL | Isolated-snapshot-only rules added to `AGENTS.md`, `CONTRIBUTING.md` and `SECURITY.md`; no database was opened, copied, altered or restored in this pass | Documentation diff; no database command was executed |
| 3 | Font notices were absent from production frontend output | `npm run build` now copies the three OFL notices to `dist/licenses/fonts/`; the Plus Jakarta notice is no longer executable | All three files byte-identical to `docs/brand/fonts/`; modes are `644` |
| 4 | Rollback used broad directory deletion | Replaced with exact-diff reversal or a reviewed per-file list; no `rm -rf` of shared directories | [Rollback instructions](#rollback-instructions) |
| 5 | Approved README banner was not used | Added `docs/brand/banners/github-readme.png` with descriptive alt text and responsive width; removed the duplicate H1 and tagline text | `README.md` header |

No official palette colour or logo artwork was changed. The hover treatment reuses existing approved tokens rather than introducing a new colour.

**Final follow-up.** The last independent review accepted all five corrections and requested one minor change: both primary accent buttons (Dashboard sync and Watchlist add) had `transition-colors`, which could briefly interpolate foreground and background between the accessible normal and hover pairs. The class was removed from exactly those two buttons, so each state switches instantly. No colour token, artwork, layout, architecture or functionality changed. Frontend tests (20 in 6 files), TypeScript and the production build pass.

## Implementation decisions

- **Rename only what users see.** `vulnwatch-core`, `vulnwatch-server`, `vulnwatch-web`, `vulnwatch-server` binary, `vulnwatch.db`, `DATABASE_URL`, `BIND_ADDR`, the `vulnwatch-theme` storage key, `SECURITY_HUB_RUN` process marker, API routes and wire enums are compatibility identifiers and stayed unchanged. The `Vuln Watch` module name also stayed.
- **Official kit is authoritative.** The five supplied documents were read and the ZIP was extracted outside the repository. Where the standalone documents and the kit overlapped, the kit's `BRAND_GUIDELINES.md` and `tokens.json` were treated as the source of truth. The kit's `SHA256SUMS.txt` verified before import.
- **No logo work.** The Keep path and gate rectangle are copied verbatim from `tokens.json` / `marks.tsx`. The shell renders them inline; no artwork was generated or reinterpreted.
- **Typography is self-hosted.** Fonts are delivered from pinned `@fontsource-variable` npm packages through hand-declared `@font-face` rules, matching the repository's existing pattern. No Google Fonts or other runtime CDN was added. Exact upstream TTFs were installed under `~/.local/share/fonts` only for the export step.
- **Outlined assets are reproducible.** The kit's guarded exporter was run with Inkscape 1.4.4 and the exact fonts. Final outlined SVGs/PNGs live under `docs/brand/logos` and `docs/brand/banners`; live-text kit sources stay separate under `docs/brand/source/live-text` so they cannot be mistaken for final artwork.
- **Theme mapping preserves meaning.** Neutral surfaces, text, borders, accent and positive status now use official Hexmoat tokens. Existing Critical/High/Update/Low and danger/warning mappings were deliberately left unchanged, as the guidelines require until an accessibility-tested change is authorized.
- **Brand assets have one home.** Guidelines, tokens, logo exports, banners, icons and font notices are under `docs/brand/`; only the favicon, ICO and Apple touch icon that the app serves are in `web/public/`.
- **Historical records were preserved.** The Phase 0 report and historical Vuln Watch review/audit material still contain "Security Hub" and old URLs; they describe earlier revisions and were not rewritten.
- **Interactive states are contrast-checked.** Normal, hover, focus and active accent states use approved token pairs, and a Vitest guard computes their WCAG ratios from `index.css` so a future token edit cannot silently reintroduce the low-contrast hover.
- **Database checks require a snapshot.** Agent and contributor instructions now forbid opening the user's database for verification, because even a read-only connection can checkpoint the WAL. No database was accessed during the correction pass.
- **Font notices travel with the build.** The documented `npm run build` copies the three OFL texts into `dist/licenses/fonts/`; the pinned font packages, same-origin delivery and CSP are unchanged.
- **README uses the approved banner.** The existing `github-readme.png` is shown with descriptive alt text and responsive width instead of repeating the wordmark and tagline as separate text.

## Complete changed-file inventory

104 paths: 24 modified tracked files and 80 added files (including this report).

| Group | Count | Paths |
| --- | --- | --- |
| Documentation and policy | 7 modified, 1 added | `README.md`, `AGENTS.md`, `CONTRIBUTING.md`, `SECURITY.md`, `docs/architecture.md`, `docs/roadmap.md`, `docs/modules/vuln-watch/README.md`; added this report |
| Application and assets | 9 modified, 4 added | `web/index.html`, `web/package.json`, `web/package-lock.json`, `web/src/index.css`, `web/src/app/App.tsx`, `web/src/app/App.test.tsx`, `web/src/components/ui.tsx`, `web/src/modules/vuln-watch/Dashboard.tsx`, `web/src/modules/vuln-watch/Watchlist.tsx`; added `web/src/theme-contrast.test.ts`, `web/public/favicon.svg`, `web/public/favicon.ico`, `web/public/apple-touch-icon.png` |
| Rust metadata and text | 4 modified | `Cargo.toml`, `server/Cargo.toml`, `server/src/main.rs`, `server/src/routes/mod.rs` (no functional code) |
| Operations and CI | 4 modified | `.github/workflows/ci.yml`, `scripts/run.sh`, `scripts/stop.sh`, `scripts/test-launchers.sh` |
| Brand package | 69 added | All files under `docs/brand/` (68 checksummed assets plus `SHA256SUMS.txt`; see next section) |
| Screenshots | 6 added | `docs/implementation/screenshots/phase-0.5-{dashboard-light,dashboard-dark,watchlist-light,asset-detail-light,mobile-light,mobile-dark}.png` |

The complete path-by-path list is in the appendix and in `hexmoat-phase0.5.diff` (which also carries binary additions).

## Before-and-after branding summary

| Aspect | Before | After |
| --- | --- | --- |
| Name | Security Hub | **Hexmoat** |
| Tagline | "Your local-first workspace for defensive cybersecurity." | **Hold the perimeter.** |
| Descriptor | Vulnerability intelligence today, unified personal security platform tomorrow | Open-source cybersecurity intelligence and security posture management platform |
| Shell mark | Generic shield with a centre dot, blue tile | **The Keep**: hexagonal curtain, courtyard, east-facing copper gate |
| Palette | Slate/blue/white neutrals | Night, Parchment, Keep, Bone, Ink, Stone, Mist, Line, Copper, Verdigris |
| Type | Inter + JetBrains Mono | **Space Grotesk** (display), **Plus Jakarta Sans** (body), JetBrains Mono (data) |
| Repository URL | `github.com/hrishi25-spec/Security-Hub` | `github.com/hrishi25-spec/Hexmoat` |
| Page title | Security Hub · Vuln Watch | Hexmoat · Vuln Watch |
| Roadmap | Phases 0–11 mixing modules and infrastructure | Product phases **0, 0.5, 1–7** over a six-module ecosystem |
| Planned modules | Mini SIEM, Network Monitor, Phishing Analyzer, CTF Notebook, Secure Share | Asset Intelligence, Threat Intelligence, Attack Surface Monitoring, Risk & Posture, Security Reporting; CTF Notebook and Secure Share excluded |
| Internal identifiers | `vulnwatch-*`, `vulnwatch.db`, `vulnwatch-theme`, `SECURITY_HUB_RUN` | **Unchanged** |

## Imported and generated brand assets

All kit checksums verified before import (`sha256sum -c SHA256SUMS.txt` in the extracted kit).

| Asset | Files | Origin |
| --- | --- | --- |
| Primary lockup | `primary-{light,dark,mono-ink,mono-reversed}.svg` + PNG | Kit source, text outlined by the kit exporter |
| Stacked lockup | `stacked-*.svg` + PNG | Same |
| Wordmark | `wordmark-*.svg` + PNG | Same |
| Symbol | `symbol-{light,dark,mono-ink,mono-reversed}.svg` | Font-independent kit original |
| Banners | GitHub README, GitHub social preview, Open Graph: SVG + PNG | Kit source, text outlined by the kit exporter |
| App icons | `favicon.svg`, `favicon.ico`, `apple-touch-icon.png`, `app-icon.svg`, `app-icon-{192,512}.png`, `avatar.svg`, `github-avatar-512.png` | Kit originals |
| Tokens and guidelines | `tokens.json`, `design-tokens/{colors,theme,typography}.css`, `contrast.md` | Kit originals |

Verification after export: no `<text>` element remains in any shipped SVG; every mark-bearing export still contains the exact Keep path string; the 68 committed brand asset files match `docs/brand/SHA256SUMS.txt` (the manifest excludes itself); and a scan found no `<script>`, event handlers, remote `href`, `@import`, `<foreignObject>`, `<iframe>` or embedded `<image>` in any SVG.

## Font sources and licensing

| Family | Upstream source (used for export) | Revision | Licence | Runtime delivery |
| --- | --- | --- | --- | --- |
| Space Grotesk | `github.com/floriankarsten/space-grotesk` | `03507d024a01282884232081fc6011c09ff4e849` | SIL OFL 1.1 | `@fontsource-variable/space-grotesk` 5.3.1 |
| Plus Jakarta Sans | `github.com/tokotype/PlusJakartaSans` | `18d1cd2f7ea10481919d2f05c1f7064b7307fc26` | SIL OFL 1.1 | `@fontsource-variable/plus-jakarta-sans` 5.3.1 |
| JetBrains Mono | `github.com/JetBrains/JetBrainsMono` (already used) | Pinned by `@fontsource-variable/jetbrains-mono` 5.3.1 | SIL OFL 1.1 | `@fontsource-variable/jetbrains-mono` 5.3.1 |

The licence texts are committed under `docs/brand/fonts/` with their wording unchanged; only upstream CRLF line endings and trailing whitespace were normalised. `npm run build` copies all three notices into `dist/licenses/fonts/`, so an independently distributed frontend bundle keeps the required OFL copyright and licence notices. No font binaries are redistributed from the brand kit; Vite bundles the licensed WOFF2 subsets from the locked npm packages. Export used Inkscape 1.4.4 (`dcaf3e7`, official AppImage extracted in user space) and Fontconfig with the exact families installed. The exporter checks family names, so appearance was also reviewed visually.

## Architecture preservation assessment

| Boundary | Evidence |
| --- | --- |
| Rust workspace and crates | `vulnwatch-core` and `vulnwatch-server` names, module layout and binary unchanged. Only doc comments and the startup log text changed |
| Axum API | No route, extractor, status code, error envelope, Host check, JSON guard, body limit or timeout changed. All 19 server tests pass |
| Database | No migration edited or added; `vulnwatch.db` default preserved. A copy of the existing database opened and served data |
| Frontend | React/TypeScript/Vite/Tailwind/TanStack Query structure unchanged. Changes are tokens, fonts, mark, title/favicon and two button text classes |
| Themes | Light/dark classes, `matchMedia` fallback and `vulnwatch-theme` persistence unchanged and re-verified |
| Local-first security | Loopback default, Vite proxy, production CSP, no CORS, no telemetry and no external runtime requests preserved |
| Dependencies | One font package removed, two added (all same family of pinned packages). No other package changes |

## Security assessment

- **CSP and browser boundary.** `web/vite.config.ts` was not modified. The production build still emits `default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'self'`. Local fonts fit `font-src 'self'`; the local favicon fits `img-src 'self'`.
- **Asset safety.** The imported SVGs are static, local and free of active content or remote references (scan above). No new third-party origin, telemetry or runtime asset request was introduced; browser network logs show only `localhost`.
- **Local service boundary.** Listeners stayed on loopback for all manual tests. Host validation, origin behaviour and the unauthenticated-API warning remain as documented. No deployment or exposure change.
- **Supply chain.** Kit checksums verified; font licences recorded; npm audit reports 0 vulnerabilities; `cargo audit` reports only the pre-existing unmaintained `chrono 0.4.45` warning (RUSTSEC-2026-0543, no fixed upgrade).
- **Accessibility and contrast.** Lighthouse accessibility scored 1.0 in both themes. Keyboard focus shows a 2 px solid copper-deep outline. Severity remains expressed by explicit text labels plus colour.
- **Interactive contrast.** A real browser matrix on the Dashboard sync button and the Watchlist add button measured every enabled state in both themes. The minimum was 6.54:1 (normal and hover/active); light hover/active reached 14.69:1 and dark normal reached 6.88:1. `web/src/theme-contrast.test.ts` independently parses the theme tokens and asserts ≥ 4.5:1 for normal, hover and active text plus ≥ 3:1 for the focus ring, so this does not depend on Lighthouse alone.

| Foreground / background | Ratio | Use |
| --- | ---: | --- |
| Ink / Parchment | 14.69:1 | Primary text, light |
| Stone / Bone | 4.57:1 | Muted text, light |
| Parchment / Keep | 13.93:1 | Primary text, dark |
| Mist / Keep | 7.04:1 | Muted text, dark |
| Copper-deep / Parchment | 6.54:1 | Accent text and normal button, light |
| Parchment / Copper-deep | 6.54:1 | Accent button text, light; also hover/active dark |
| Parchment / Ink | 14.69:1 | Accent hover/active, light |
| Copper-bright / Night | 6.88:1 | Accent text and normal button, dark |
| Night / Copper-bright | 6.88:1 | Accent button text, dark |
| Verdi / Bone | 4.58:1 | Positive status, light |
| Verdi-bright / Keep | 4.67:1 | Positive status, dark |
| Copper gate / Parchment | 3.59:1 | Logo mark only (not body text) |
| Copper gate / Night | 4.47:1 | Logo mark only (not body text) |

## Test commands and actual results

Environment: Arch Linux, Rust/Cargo 1.100.1, Node 24.23.0, npm 11.x, Bash 5, ShellCheck installed. Rust commands ran at the repository root; web commands ran in `web/`.

| Check | Command | Actual result |
| --- | --- | --- |
| Rust format | `cargo fmt --check` | Pass, no output |
| Rust build | `cargo build --locked --workspace` | Pass |
| Rust check | `cargo check --locked --workspace` | Pass |
| Clippy | `cargo clippy --locked --workspace --all-targets -- -D warnings` | Pass |
| Rust tests | `cargo test --locked --workspace` | **83 + 19 passed**, 0 failed, 3 live tests ignored |
| Rust audit | `cargo audit` | 253 dependencies; one known warning: `chrono 0.4.45`, RUSTSEC-2026-0543, no fixed upgrade |
| Web install | `npm ci` | 112 packages installed from lockfile |
| Web tests | `npm test` | **20 passed in 6 files** (12 existing + 8 contrast assertions) |
| TypeScript | `npm run typecheck` | Pass |
| Production build | `npm run build` | Pass; CSP meta injected; only the three approved font families bundled; OFL notices copied to `dist/licenses/fonts/` |
| Font notices in build | `cmp docs/brand/fonts/OFL-*.txt web/dist/licenses/fonts/...` | All three byte-identical; modes `644` |
| Web audit | `npm audit` | 0 vulnerabilities |
| Launcher syntax | `bash -n run.sh stop.sh scripts/*.sh` | Pass |
| ShellCheck | `shellcheck -x run.sh stop.sh scripts/*.sh` | Pass, clean |
| Launcher lifecycle | `./scripts/test-launchers.sh` | "Launcher lifecycle checks passed." |
| Whitespace | `git diff --check HEAD`; also `git diff --check` with every addition intent-to-added | Pass, no output |
| Database compatibility | `sqlite3 vulnwatch.db ".backup …"`, open the copy with the new server, compare dumps | `integrity_check` ok; dumps identical (1,898 lines); API served the existing asset. **Not re-run in the correction pass; no database was opened.** |
| API and manual sync | Isolated database, three synthetic assets, `POST /api/sync` | `{"assets_ok":3,"assets_failed":0,"new_matches":9,"newly_fixed":0,"skipped_records":0,"kev_warning":null,"errors":[]}` |
| Interactive contrast | Playwright, real hover/focus/mouse-down on both accent buttons, both themes | Minimum **6.54:1**; light normal 6.54, hover/focus/active 14.69; dark normal 6.88, hover/focus/active 6.54 |
| Browser | Playwright against dev and production preview | See below; 0 console errors/warnings, no external requests |
| Accessibility | Lighthouse, light and dark | Accessibility 1.0, Best Practices 1.0; SEO 0.8 only for missing/invalid `robots.txt` |
| Hosted CI | GitHub Actions | **Not run** (no push authorized); workflow commands were run locally |

Live-feed checks stayed separate from deterministic tests. The three `#[ignore]`d live Rust tests were not re-run in this phase; the manual sync above exercised both CISA KEV and OSV through the running API. Results depend on current feed data.

## Browser screenshots

Captured with Playwright at 1440×900 and 390×844, light and dark, against the isolated database after the manual sync.

| View | File |
| --- | --- |
| Dashboard, light, desktop | [`screenshots/phase-0.5-dashboard-light.png`](screenshots/phase-0.5-dashboard-light.png) |
| Dashboard, dark, desktop | [`screenshots/phase-0.5-dashboard-dark.png`](screenshots/phase-0.5-dashboard-dark.png) |
| Watchlist, light, desktop | [`screenshots/phase-0.5-watchlist-light.png`](screenshots/phase-0.5-watchlist-light.png) |
| Asset detail, light, desktop | [`screenshots/phase-0.5-asset-detail-light.png`](screenshots/phase-0.5-asset-detail-light.png) |
| Dashboard, light, mobile | [`screenshots/phase-0.5-mobile-light.png`](screenshots/phase-0.5-mobile-light.png) |
| Dashboard, dark, mobile | [`screenshots/phase-0.5-mobile-dark.png`](screenshots/phase-0.5-mobile-dark.png) |

No screenshot was refreshed in the correction pass. The normal-state colours, layout and content are unchanged; the revised hover/active treatment cannot appear in a static capture, and the README banner is not an app view. The six committed captures remain accurate for the current UI.

Additional browser evidence:

- **Theme persistence.** Toggling to dark stored `vulnwatch-theme=dark` and survived reload; toggling back stored `light` and survived reload.
- **Responsive layout.** No horizontal overflow on the dashboard at 1440, 1024, 768, 640, 390 or 360 px.
- **Network.** Development: 32 requests, all `localhost`. Production preview: 9 requests, all `localhost`; fonts and favicon returned 200 under the CSP.
- **Keyboard.** First Tab focuses Dashboard with a visible `2px solid rgb(140, 62, 22)` outline.
- **Interactive accent states.** Real hover, focus and mouse-down readings on Dashboard and Watchlist buttons in both themes; every enabled state measured at least 6.54:1.
- **Probe isolation.** An initial active-state probe was discarded: it sampled colours mid-transition and released the mouse over the live buttons, causing one sync and one rejected empty-form submit on the isolated database. The final matrix waits for transitions and blocks click/submit; it never touched the user's database or real data.
- **Production preview.** Title "Hexmoat · Vuln Watch", body font Plus Jakarta Sans, display font Space Grotesk, all three font families loaded, no console messages.

## Outstanding issues

- **Hosted CI was not run.** No push was authorized. The workflow and every command it runs were executed locally.
- **RustSec `chrono` warning remains.** RUSTSEC-2026-0543 (unmaintained) has no fixed upgrade. It is documented, not suppressed, and unrelated to this rebrand.
- **Lighthouse SEO flag.** `robots.txt` is absent, so Vite serves the SPA HTML for that path. This predates Phase 0.5 and was not changed.
- **Database compatibility side effect.** Making a consistent `.backup` copy required SQLite to open the existing database. On close it checkpointed the existing WAL into `vulnwatch.db` and removed the `-wal`/`-shm` sidecars (the main file grew from 155,648 to 163,840 bytes). No application wrote data: the logical dump is identical (1,898 lines), `integrity_check` is `ok`, and the API served the existing asset. The correction pass opened no database and did not attempt to reconstruct the removed sidecars; future checks must operate only on a pre-made snapshot.
- **Export tooling is user-space.** Inkscape was an extracted official AppImage because the system package would need sudo. It is not installed into the repository or committed.
- **No paused work.** No TODOs or partial assets were left in the tree.

## Known limitations

- Internal names remain `vulnwatch-*` by design. They will appear in paths, logs and package metadata until a separately reviewed compatibility migration.
- Severity colours are the existing mappings, not a Hexmoat-native severity palette. Changing them needs the accessibility-tested review the guidelines require.
- The outlined lockups are final for the approved fonts. Regeneration needs the live-text sources plus exact fonts; a fallback render must never be distributed.
- Brand assets are static SVGs/PNGs. GitHub's SVG handling may vary, so PNG banners are available for upload.
- The app has no web manifest or service worker; the favicon and Apple touch icon are the only browser icons.
- The OFL notices are copied by the documented `npm run build`; invoking `vite build` directly bypasses that copy step.
- The README header uses the approved PNG banner; hosts that sanitize images fall back to its alt text.
- The unauthenticated API still assumes a trusted local machine and remains loopback-only by default.

## Rollback instructions

No commit exists to reset. The review archive and diff in the parent workspace are a backup of this work.

1. Keep `hexmoat-phase0.5.diff` and `hexmoat-phase0.5-review.tar.gz` outside the repository, and inspect `git status --short --untracked-files=all`. It should match the appendix exactly (104 paths).
2. **Preferred, exact reversal:** from the repository root run `git add -N .`, then `git apply -R ../hexmoat-phase0.5.diff`, then `git reset`. Reverse-applying the diff restores modified files and removes only the files the diff added. It leaves unrelated untracked files alone.
3. **Manual alternative:** revert the 24 tracked edits with an explicit path list, for example `git restore -- README.md AGENTS.md CONTRIBUTING.md SECURITY.md Cargo.toml docs/architecture.md docs/roadmap.md docs/modules/vuln-watch/README.md .github/workflows/ci.yml scripts/run.sh scripts/stop.sh scripts/test-launchers.sh server/Cargo.toml server/src/main.rs server/src/routes/mod.rs web/index.html web/package.json web/package-lock.json web/src/index.css web/src/app/App.tsx web/src/app/App.test.tsx web/src/components/ui.tsx web/src/modules/vuln-watch/Dashboard.tsx web/src/modules/vuln-watch/Watchlist.tsx`. Then delete only the 80 added paths listed in the appendix, one reviewed file at a time. Never delete a parent directory such as `docs/brand` or `web/public`: it may later contain unrelated work.
4. Restore frontend dependencies from the reverted lockfile: `cd web && npm ci`.
5. Re-run `cargo check --locked --workspace` and `(cd web && npm test && npm run typecheck)` to confirm the baseline.

Do not use `git clean -fd` or broad `rm -rf` commands: either can destroy unrelated files. No database rollback is needed or permitted.

## Recommended next steps

1. Owner review of this report, the six screenshots, `hexmoat-phase0.5.diff` and the brand directory.
2. Update the remaining GitHub repository presentation from the approved kit: social preview (`docs/brand/banners/github-social-preview.png`), avatar (`docs/brand/icons/github-avatar-512.png`), description and roadmap link. The README banner is already integrated. These remote settings were not changed.
3. Confirm the brand licence/notice placement with the owner before release.
4. Authorize a push and run hosted CI; then commit in reviewable groups, for example:
   - `feat(brand): import the official Hexmoat identity and outlined assets`
   - `feat(web): apply Hexmoat typography, tokens and shell mark`
   - `fix(web): keep accent hover and active states above 4.5:1`
   - `docs: rebrand project documentation to Hexmoat`
   - `chore: update launcher, server and package metadata branding`
   - `docs: add Phase 0.5 implementation report and screenshots`
5. Start Phase 1 (Vuln Watch maturity) only after Phase 0.5 is approved and merged.

## Appendix: complete changed-file inventory

```text
 M .github/workflows/ci.yml
 M AGENTS.md
 M CONTRIBUTING.md
 M Cargo.toml
 M README.md
 M SECURITY.md
 M docs/architecture.md
 M docs/modules/vuln-watch/README.md
 M docs/roadmap.md
 M scripts/run.sh
 M scripts/stop.sh
 M scripts/test-launchers.sh
 M server/Cargo.toml
 M server/src/main.rs
 M server/src/routes/mod.rs
 M web/index.html
 M web/package-lock.json
 M web/package.json
 M web/src/app/App.test.tsx
 M web/src/app/App.tsx
 M web/src/components/ui.tsx
 M web/src/index.css
 M web/src/modules/vuln-watch/Dashboard.tsx
 M web/src/modules/vuln-watch/Watchlist.tsx
?? docs/brand/BRAND_GUIDELINES.md
?? docs/brand/README.md
?? docs/brand/SHA256SUMS.txt
?? docs/brand/banners/github-readme.png
?? docs/brand/banners/github-readme.svg
?? docs/brand/banners/github-social-preview.png
?? docs/brand/banners/github-social-preview.svg
?? docs/brand/banners/open-graph.png
?? docs/brand/banners/open-graph.svg
?? docs/brand/design-tokens/colors.css
?? docs/brand/design-tokens/contrast.md
?? docs/brand/design-tokens/theme.css
?? docs/brand/design-tokens/typography.css
?? docs/brand/fonts/OFL-JetBrainsMono.txt
?? docs/brand/fonts/OFL-PlusJakartaSans.txt
?? docs/brand/fonts/OFL-SpaceGrotesk.txt
?? docs/brand/icons/app-icon-192.png
?? docs/brand/icons/app-icon-512.png
?? docs/brand/icons/app-icon.svg
?? docs/brand/icons/apple-touch-icon.png
?? docs/brand/icons/avatar.svg
?? docs/brand/icons/favicon.ico
?? docs/brand/icons/favicon.svg
?? docs/brand/icons/github-avatar-512.png
?? docs/brand/logos/primary-dark.png
?? docs/brand/logos/primary-dark.svg
?? docs/brand/logos/primary-light.png
?? docs/brand/logos/primary-light.svg
?? docs/brand/logos/primary-mono-ink.png
?? docs/brand/logos/primary-mono-ink.svg
?? docs/brand/logos/primary-mono-reversed.png
?? docs/brand/logos/primary-mono-reversed.svg
?? docs/brand/logos/stacked-dark.png
?? docs/brand/logos/stacked-dark.svg
?? docs/brand/logos/stacked-light.png
?? docs/brand/logos/stacked-light.svg
?? docs/brand/logos/stacked-mono-ink.png
?? docs/brand/logos/stacked-mono-ink.svg
?? docs/brand/logos/stacked-mono-reversed.png
?? docs/brand/logos/stacked-mono-reversed.svg
?? docs/brand/logos/symbol-dark.svg
?? docs/brand/logos/symbol-light.svg
?? docs/brand/logos/symbol-mono-ink.svg
?? docs/brand/logos/symbol-mono-reversed.svg
?? docs/brand/logos/wordmark-dark.png
?? docs/brand/logos/wordmark-dark.svg
?? docs/brand/logos/wordmark-light.png
?? docs/brand/logos/wordmark-light.svg
?? docs/brand/logos/wordmark-mono-ink.png
?? docs/brand/logos/wordmark-mono-ink.svg
?? docs/brand/logos/wordmark-mono-reversed.png
?? docs/brand/logos/wordmark-mono-reversed.svg
?? docs/brand/scripts/export_text_assets.py
?? docs/brand/source/live-text/banners/github-readme.svg
?? docs/brand/source/live-text/banners/github-social-preview.svg
?? docs/brand/source/live-text/banners/open-graph.svg
?? docs/brand/source/live-text/logos/primary-dark.svg
?? docs/brand/source/live-text/logos/primary-light.svg
?? docs/brand/source/live-text/logos/primary-mono-ink.svg
?? docs/brand/source/live-text/logos/primary-mono-reversed.svg
?? docs/brand/source/live-text/logos/stacked-dark.svg
?? docs/brand/source/live-text/logos/stacked-light.svg
?? docs/brand/source/live-text/logos/stacked-mono-ink.svg
?? docs/brand/source/live-text/logos/stacked-mono-reversed.svg
?? docs/brand/source/live-text/logos/wordmark-dark.svg
?? docs/brand/source/live-text/logos/wordmark-light.svg
?? docs/brand/source/live-text/logos/wordmark-mono-ink.svg
?? docs/brand/source/live-text/logos/wordmark-mono-reversed.svg
?? docs/brand/tokens.json
?? docs/implementation/phase-0.5-report.md
?? docs/implementation/screenshots/phase-0.5-asset-detail-light.png
?? docs/implementation/screenshots/phase-0.5-dashboard-dark.png
?? docs/implementation/screenshots/phase-0.5-dashboard-light.png
?? docs/implementation/screenshots/phase-0.5-mobile-dark.png
?? docs/implementation/screenshots/phase-0.5-mobile-light.png
?? docs/implementation/screenshots/phase-0.5-watchlist-light.png
?? web/public/apple-touch-icon.png
?? web/public/favicon.ico
?? web/public/favicon.svg
?? web/src/theme-contrast.test.ts
```
