# Security Hub roadmap

Phase numbers describe the proposed development sequence. The original Vuln Watch MVP shipped first. Phase 0 groups the later restructuring that lets Security Hub grow around it. Only Vuln Watch runs today. Later phases are proposals with no delivery dates.

| Phase | Status | Scope |
| --- | --- | --- |
| 0 | Implemented locally | [Security Hub architectural restructuring](implementation/phase-0-report.md), common shell, module boundaries and compatibility checks |
| 1 | Completed | [Original Vuln Watch MVP](modules/vuln-watch/README.md) with manual watchlists, OSV, CISA KEV, priorities and match status |
| 2 | Proposed next | Automatic software inventory and asset discovery |
| 3 | Proposed | Background synchronization, job outcomes and scan history |
| 4 | Proposed | Notifications and expanded vulnerability intelligence, including potential NVD and EPSS enrichment |
| 5 | Proposed | Shared Security Hub infrastructure where multiple modules need the same inventory, scheduling, settings or notification behavior |
| 6 | Proposed | Mini SIEM for local journald events, authentication analysis, detections and incident timelines |
| 7 | Proposed | Network Monitor for inventory and change detection on explicitly authorized systems and networks |
| 8 | Proposed | Phishing Analyzer for defensive email and URL inspection with isolated, restricted fetching |
| 9 | Proposed | CTF Notebook for searchable private research and lab notes |
| 10 | Proposed | Secure Share with client-side encryption, ciphertext storage and expiry policies |
| 11 | Proposed | Cross-module security event and threat correlation |

## Next development work

Begin Phase 2 with a read-only, opt-in Arch Linux inventory design. Work through these questions before enabling automatic matching.

- **Provenance.** Distinguish pacman-managed repository packages, foreign packages and confirmed AUR provenance. Keep distribution release numbers separate from upstream versions.
- **Coverage.** Define inputs for Python environments, Node.js dependency trees, Rust dependencies and SBOM import. Record what each source can establish and represent uncertainty explicitly.
- **Reconciliation.** Track version changes while preserving manual assets, notes and finding history. Preview additions and conflicts before modifying a watchlist.
- **Privacy.** Show what will leave the machine and require an explicit choice before sending discovered coordinates to an external feed. Avoid exporting a full local inventory by default.
- **Verification.** Use fixture inventories and temporary databases to test duplicate identities, distribution backports, version changes, removals, interrupted imports and mapping errors.

The [architecture](architecture.md#extending-the-platform) keeps this work close to Vuln Watch's validation and matching logic. Inventory can become a shared capability when another consumer needs the same asset model.
