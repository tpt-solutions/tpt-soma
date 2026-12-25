# Changelog

All notable changes to `tpt-soma-core` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this crate uses [Semantic Versioning](https://semver.org/). Until 1.0.0, minor versions may include breaking changes.

## [Unreleased]

### Added

- Postgres connection pooling (`create_pool`) and migration runner (`run_migrations`) over `sqlx`, with `CoreError`.
- Nine versioned SQL migrations, from the audit ledger through the Phase 1 to Phase 4 schemas, the Plexus graph schema, simulation-to-Chronos mirroring, and clinical adverse events.
- Query helpers for variants, expression, UMAP clusters, cohort samples, clinical observations, CGM readings, organ imaging, and cross-phase subject summaries.
- Plexus graph helpers: `graph_neighbors`, `graph_bfs`, and `plex_match`.
- `ObjectStoreClient` for MinIO and S3, with checksum-on-write.
- `DifferentialPrivacy` with the Laplace mechanism, per-cohort epsilon budgets (`spend_budget`, `remaining_budget`), and `BudgetError`.
- `DifferentialPrivacyService` with `cohort_aggregate_export` and `cross_domain_aggregate_export`, the single enforcement path for aggregate releases.
- Optional `BudgetAuditHook`, so each budget spend can be recorded in the audit ledger.
- Federated result support: scope-key derivation, signed result envelopes, and ledger-consistency proofs.
- Test helpers (`test_pool`) and tests for differential-privacy behavior, cross-phase data, and load.

### Known limitations

- Epsilon spend is held in an in-memory map inside `DifferentialPrivacy`, so balances reset when the process restarts. The audit hook records each spend, but nothing restores balances from it yet.
