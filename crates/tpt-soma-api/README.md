# tpt-soma-api

HTTP and Arrow Flight API server for `tpt-soma`, with capability-token authentication, route-level authorization policy, audit logging, and differential-privacy enforcement on aggregate exports.

Part of the [`tpt-soma`](https://github.com/tpt-soma/tpt-soma) multi-scale computational physiology platform.

## Status

Pre-release (`0.1.0`, not yet published). APIs and route shapes may change before a stable release. See [CHANGELOG.md](CHANGELOG.md).

## Overview

`tpt-soma-api` is the single entry point researchers and internal services use to reach the platform. It exposes two transports over the same authorization model:

- **HTTP/JSON** (`axum`) under `/api/v1/...` for ingestion, cohort aggregates, CGM and clinical trajectories, simulations, and graph queries.
- **Arrow Flight** (`tonic`) for columnar bulk reads, so notebooks (JupyterLab, RStudio) can pull large Arrow record batches directly.

Every protected request must carry a signed [capability token](../tpt-soma-capability). The server verifies the Ed25519 signature, expiry, and revocation status, then checks the token's resource class, action, and cohort scope against the route's policy before any data is touched. Each decision is written to the hash-chained audit ledger in [`tpt-soma-audit`](../tpt-soma-audit) by the single capability-middleware choke point, not per endpoint.

## Features

- **Capability-gated HTTP routes.** `auth::capability_middleware` enforces the token on every protected route.
- **Route-level policy.** Each route maps to the resource classes and the minimum action it may touch (`enforce_route_policy`, `required_capability_for`).
- **Graph-scope enforcement.** Tokens may carry a `graph_scope` list restricting which OSG node or edge IDs they can traverse (`graph_scope_allows`).
- **Differential privacy on aggregates.** Cohort count and cross-domain export endpoints route through `tpt-soma-core`'s DP service and debit the cohort's epsilon budget.
- **Arrow Flight service.** `FlightServer` requires a valid token on every call and checks the resource-class policy for the requested data type.
- **Query fingerprinting.** `compute_query_fingerprint` produces a stable fingerprint of each query for the audit trail, so no raw PHI values enter the ledger.
- **Fail-closed key loading.** `load_signing_key` refuses to start without a key when `TPT_ENFORCE_SECRETS=1` is set. Without it, a development key is generated with a loud warning.

## Endpoints

All routes are prefixed with `/api/v1`. Path parameters are shown with `:name`.

| Area | Routes |
|------|--------|
| Ingestion | `POST /ingest/cgm`, `/ingest/fhir-observation`, `/ingest/h5ad`, `/ingest/imaging`, `/ingest/organ-csv`, `/ingest/vcf` |
| Genomics and single-cell | `GET /variants/:sample_id`, `/variants/:sample_id/:variant_id`, `/expression/:sample_id`, `/expression/gene/:gene_id`, `/umap/:sample_id`, `/umap/:sample_id/cluster/:cluster`, `GET /join/variant-expression` |
| Cohorts | `GET /cohorts/:cohort_id/samples`, `POST /cohorts/:cohort_id/aggregate/count`, `POST /cohorts/:cohort_id/aggregate/cross-domain` |
| Clinical and CGM | `GET /cgm/:subject_id`, `/cgm/:subject_id/variability`, `GET /clinical-observations/:subject_id/:loinc_code/trajectory`, `GET /organ-imaging/:subject_id` |
| Organ systems | `GET /organ-system-graph`, `GET /organ-system-graph/cascade` |
| Subjects | `GET /subjects/:patient_id/cross-phase-summary` |
| Simulation | `POST /simulate`, `GET /simulations/:run_id`, `POST /simulations/:run_id/aggregate/count` |

Consult `src/server.rs` for the authoritative route table and the exact request and response shapes.

## Binaries

| Binary | Source | Purpose |
|--------|--------|---------|
| `tpt-soma-api` | `src/main.rs` | HTTP API server |
| `tpt-soma-flight` | `src/flight_main.rs` | Arrow Flight server |
| `tpt-soma-admin` | `src/bin/admin.rs` | Administrative tooling, including issuing capability tokens |

## Library use

The crate also exposes its server types for embedding or testing:

```rust
use tpt_soma_api::{ApiServer, AuthState, FlightServer};
```

`ApiServer` builds the axum router with the capability middleware applied. `FlightServer` implements the Arrow Flight service. `AuthState` carries the verifying key and revocation list the middleware uses.

## Configuration

| Setting | Effect |
|---------|--------|
| Signing key path | Passed to `load_signing_key`. Must be a 32-byte Ed25519 key file. A missing or unreadable file is a hard error. |
| `TPT_ENFORCE_SECRETS=1` | Refuses to start without a configured signing key. Use this in every non-development deployment. |
| `TPT_AUTH_BOOTSTRAP_USER` / `TPT_AUTH_BOOTSTRAP_PASSWORD` | Bootstrap credentials for the Keystone database in the Compose deployment (see `.env.example`). |

## Testing

```bash
cargo test -p tpt-soma-api
```

- `tests/capability_middleware_in_memory.rs` runs the middleware without a database.
- `tests/capability_middleware.rs` exercises it against Postgres and needs a running database.
- `tests/e2e_flight.rs` and `tests/e2e_real_phi_pilot.rs` are end-to-end tests that need the full stack.

## Dependencies on other crates

`tpt-soma-core`, `tpt-soma-capability`, `tpt-soma-audit`, `tpt-soma-ingest`, `tpt-soma-genomica`, `tpt-soma-cytos`, `tpt-soma-organon`, `tpt-soma-chronos`, and `tpt-soma-simulacrum`.

## License

Licensed under either of [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE) at your option.
