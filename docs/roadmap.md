# Hexmoat roadmap

Hexmoat is an open-source cybersecurity intelligence and security posture management platform. **Vuln Watch** is the only implemented module today. Every later phase is a proposal with no delivery date, and future modules stay documentation-only until their own scope is agreed and implemented.

## Product ecosystem

1. Vuln Watch
2. Asset Intelligence
3. Threat Intelligence
4. Attack Surface Monitoring
5. Risk & Posture
6. Security Reporting

CTF Notebook and Secure Share are excluded from the current product scope.

## Development phases

| Phase | Status | Scope |
| --- | --- | --- |
| 0 | Completed | Platform foundation, common shell, module boundaries and compatibility checks ([report](implementation/phase-0-report.md)) |
| 0.5 | Current | Hexmoat transition: official identity, typography, brand assets and documentation ([report](implementation/phase-0.5-report.md)) |
| 1 | Next | Vuln Watch maturity: usability, reliability and vulnerability-intelligence depth |
| 2 | Proposed | Asset Intelligence: opt-in software inventory and asset discovery |
| 3 | Proposed | Threat Intelligence: advisory, exploitation and threat-context enrichment |
| 4 | Proposed | Attack Surface Monitoring: inventory and change detection on explicitly authorized systems and networks |
| 5 | Proposed | Risk & Posture: shared risk model, prioritization and posture views |
| 6 | Proposed | Security Reporting and the unified dashboard |
| 7 | Proposed | Hexmoat v1.0: a stable, documented platform release |

Phase numbers describe the product sequence, not a commitment to ship every item. The original Vuln Watch MVP shipped before the Phase 0 restructuring. See the [architecture](architecture.md) for current boundaries.

## Next development work

Phase 0.5 stops the rebranding work: no functional module is added while the identity change is reviewed. Phase 1 then works on Vuln Watch within its existing contract. Candidate work, drawn from the module's documented limitations, includes:

- Scheduled or background synchronization with visible job outcomes and scan history.
- Notifications and richer vulnerability context such as EPSS or NVD enrichment, if a feed decision is made.
- Faster review flows for long watchlists while keeping sync sequential and polite to the public APIs.

Automatic software inventory belongs to Asset Intelligence (Phase 2). Its open design questions are provenance (repository packages versus foreign or AUR packages), coverage across language ecosystems and SBOM import, reconciliation without losing notes or status history, privacy of what leaves the machine, and fixture-based verification. The [architecture](architecture.md#extending-the-platform) keeps that work close to Vuln Watch's validation and matching logic.
