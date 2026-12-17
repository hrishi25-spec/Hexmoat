# Security policy

## Supported deployment

Hexmoat supports one trusted user running the UI and API on the same local machine. **Never publish the current unauthenticated API or Vite server to a network.** Keep the API on `127.0.0.1` or `[::1]` and Vite on localhost. Avoid wildcard binds, public tunnels, port forwarding and shared reverse proxies. The Rust server logs a warning if explicitly configured off loopback. A warning does not block the bind.

Local applications and other users able to reach the listener can read or change data and trigger syncs. A non-browser client can supply its own Host header. The browser controls below cannot authenticate a user. A shared computer, compromised local account or publicly reachable service falls outside this deployment model.

## Local data and external requests

- SQLite stores the watchlist, notes, matches, current statuses, first-seen times and cached advisory data without application-level encryption. Protect the checkout, database, WAL files, logs and backups with local access controls.
- Manual sync downloads CISA KEV and sends package names, ecosystems, exact versions and any pagination tokens to OSV over HTTPS. Choose watchlist entries with that disclosure in mind. Notes and user decisions stay local. Opening an external advisory link takes the browser to the corresponding CVE or GitHub page.
- Keep credentials and private settings out of source code, commits, issue reports, screenshots and browser bundles. Copy [`.env.example`](.env.example) for local settings. Treat `VITE_` variables as public. Check ignore rules when using a custom database filename or backup location.
- Test using `sqlite::memory:` or a new database in a private temporary directory. Never reset, overwrite or run destructive tests against a user's database, and never open the user's existing database just to verify it: SQLite may checkpoint the WAL and remove its sidecars on close. Use an isolated snapshot copied while the app is stopped, and do not reconstruct or delete the original sidecars.

## Reporting a vulnerability

Use the private vulnerability reporting option on the [Hexmoat repository](https://github.com/hrishi25-spec/Hexmoat) if the owner has enabled it. If it is unavailable, ask the maintainer for a private channel using a neutral message with no vulnerability details. Keep sensitive findings out of public issues and pull requests.

Privately include the affected revision, deployment mode, impact, minimal reproduction using synthetic inputs and any suggested mitigation. Redact personal paths, logs, tokens, package inventories and database content. Limit testing to systems and data you control or have explicit authorization to test. Coordinate disclosure with the maintainer.

## Requirements for security-sensitive changes

- **HTTP.** Preserve the loopback Host allow-list with the effective port, JSON Content-Type checks for POST, PUT and PATCH, the 16 KiB extractor limit and the 30-second non-sync timeout. Keep error statuses and safe JSON messages. Do not enable permissive CORS. Verify rejected [cross-origin preflights](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CORS) and invalid Host values.
- **Browser.** Keep same-origin `/api` requests, Vite's [Host protections](https://vite.dev/config/server-options.html#server-allowedhosts), self-hosted fonts and the production [Content Security Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy). Development HMR omits the build-only policy. Render untrusted strings as text. Validate external advisory IDs against their intended hosts. Brand SVGs and icons are static local files with no scripts or remote references; keep them that way.
- **Storage.** Preserve strict asset validation, bound SQL parameters, transactions, foreign keys and migration checksums. Protect `fixed` from manual transitions. Verify retained data on an isolated upgrade.
- **Feeds.** Keep HTTPS-only rustls requests, at most three redirects, a 10-second connection timeout and a 30-second request timeout. Enforce streaming limits of 16 MiB for KEV and 32 MiB per OSV page, with at most 64 MiB and ten pages per query. Reject incomplete results. A failed query must preserve prior findings. A failed or empty KEV refresh must preserve the prior catalog.
- **Operations.** Keep one sync at a time per process, controlled shutdown and checkout-specific process selection. Preserve lockfiles and security checks. Review dependency audit output, document unresolved warnings and add tests for each changed control.

See [architecture](docs/architecture.md) for implementation locations and [CONTRIBUTING.md](CONTRIBUTING.md) for verification commands.
