# tpt-soma-core

The Keystone data-access layer for `tpt-soma`: Postgres connection pooling, versioned SQL migrations, query helpers (including Plexus graph queries), an object-store client for MinIO and S3, and the differential-privacy foundation that every aggregate export must pass through.

Part of the [`tpt-soma`](https://github.com/tpt-soma/tpt-soma) multi-scale computational physiology platform.

## Status

Pre-release (`0.1.0`, not yet published). See [CHANGELOG.md](CHANGELOG.md).

## Overview

`tpt-soma` stores all relational, graph, and time-series state in the sibling `tpt-keystone-db` project, reached over the standard Postgres wire protocol with `sqlx`. Large raw files such as omics data and imaging live in S3-compatible object storage and are referenced by URI.

This crate is the shared foundation the domain crates build on. It does not contain domain logic.

## Modules

| Module | Purpose |
|--------|---------|
| `connection` | Pool creation (`create_pool`), migration runner (`run_migrations`), and `CoreError`. |
| `migrations` | Migration helpers. Migrations themselves are plain SQL in `migrations/`. |
| `query` | Query helpers for standard SQL and Plexus graph traversal (`graph_neighbors`, `graph_bfs`, `plex_match`). |
| `store` | `ObjectStoreClient`, a MinIO/S3 wrapper that verifies checksums on write. |
| `dp` | Differential privacy: the Laplace mechanism, per-cohort epsilon budgets, and the export paths that consume them. |
| `federated` | Signed result envelopes and ledger-consistency proofs for federated results. |
| `test_helpers` | `test_pool()` for tests that need a database. |

## Differential privacy

Counts and sums leave the platform only through `DifferentialPrivacyService`:

- `noisy_count` adds Laplace noise calibrated to the query's sensitivity and the configured epsilon.
- `spend_budget` debits a cohort's epsilon budget and fails with `BudgetError` when the budget is exhausted.
- `cohort_aggregate_export` is the single-cohort export path.
- `cross_domain_aggregate_export` releases one count that combines several data classes for the same cohort, and spends the cohort's budget once.
- An optional `BudgetAuditHook` records each spend in the audit ledger.

```rust
use tpt_soma_core::DifferentialPrivacy;

let dp = DifferentialPrivacy::new(1.0);
let released = dp.noisy_count(42, 1.0);
println!("released count: {released:.2}");
```

## Migrations

Migrations are applied in filename order:

| Migration | Adds |
|-----------|------|
| `20240101000001_init_audit.sql` | Audit ledger table |
| `20240101000002_init_phase1_schema.sql` | Phase 1 genomic and sample schema |
| `20240101000003_scrna_umap.sql` | Single-cell expression and UMAP coordinates |
| `20240101000004_plexus_graph_schema.sql` | Plexus graph schema |
| `20240101000005_phase2_organon_chronos.sql` | Clinical observations and CGM readings |
| `20240101000006_phase3_simulacrum.sql` | Simulation runs, parameters, and outputs |
| `20240101000007_phase4_osg.sql` | Ontological Soma Graph tables |
| `20240101000008_simulation_chronos_mirror.sql` | Mirroring of simulation outputs into Chronos |
| `20240101000009_clinica_adverse_events.sql` | Clinical adverse-event table |

## Usage

```rust
use tpt_soma_core::{create_pool, run_migrations};

async fn setup(url: &str) -> Result<(), tpt_soma_core::CoreError> {
    let pool = create_pool(url).await?;
    run_migrations(&pool).await?;
    Ok(())
}
```

## Testing

```bash
cargo test -p tpt-soma-core
```

- `tests/dp_tests.rs` checks noise statistics and budget exhaustion.
- `tests/cross_phase_test.rs` checks data that spans phases.
- `tests/load_test.rs` is a load test and is slower than the others.

Database-backed tests need a running Keystone instance.

## License

Licensed under either of [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE) at your option.
