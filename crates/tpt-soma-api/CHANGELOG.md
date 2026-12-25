# Changelog

All notable changes to `tpt-soma-api` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this crate uses [Semantic Versioning](https://semver.org/). Until 1.0.0, minor versions may include breaking changes.

## [Unreleased]

### Added

- HTTP API server (`ApiServer`, `tpt-soma-api` binary) under `/api/v1`, covering ingestion, cohorts, variants, expression, UMAP, CGM, clinical trajectories, organ imaging, organ-system graph, cross-phase subject summaries, and simulations.
- Arrow Flight server (`FlightServer`, `tpt-soma-flight` binary) with a capability check on every call.
- Capability middleware (`capability_middleware`) that verifies token signature, expiry, revocation, resource class, action, and cohort scope.
- Route-level authorization policy (`enforce_route_policy`, `required_capability_for`), covering each protected route's resource classes and minimum action.
- Flight resource-class policy restricting which data classes each Flight data type may be read under.
- Graph-scope enforcement (`graph_scope_allows`) for tokens restricted to specific OSG nodes or edges.
- Cross-domain aggregate export endpoint, which releases one differentially private count across several data classes and spends the cohort's budget once.
- Query fingerprinting (`compute_query_fingerprint`) for audit records, so no raw PHI values are logged.
- Admin tooling (`tpt-soma-admin` binary) for issuing capability tokens.
- Signing-key loading (`load_signing_key`). With `TPT_ENFORCE_SECRETS=1` the server refuses to start without a configured key.

### Security

- With `TPT_ENFORCE_SECRETS=1`, signing-key loading fails closed: the server refuses to start rather than generating an ephemeral key.
- Without that setting, an ephemeral development key is generated and a warning is logged.
