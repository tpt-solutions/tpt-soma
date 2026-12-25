# Changelog

All notable changes to `tpt-soma-audit` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this crate uses [Semantic Versioning](https://semver.org/). Until 1.0.0, minor versions may include breaking changes.

## [Unreleased]

### Added

- `AuditLedger` for appending hash-chained events to Postgres, with tail-hash lookup.
- `AuditEvent` schema: actor, data class, action, cohort or sample scope, timestamp, query fingerprint, and outcome. Raw PHI values are excluded by design.
- Chain-integrity verification: `verify_chain` for the database and `verify_chain_in_memory` for slices of events. Returns a `ChainReport`.
- `ComplianceReporter` for cohort access reports over a date range.
- `run_integrity_check` and `generate_compliance_report` job helpers.
- `audit-cli` binary with `verify-chain` and `cohort-access` subcommands.
- Integrity tests covering detection of modified or reordered events.

### Known limitations

- Chain mismatches are printed as diagnostics. There is no alerting integration yet.
- The head hash is not yet exported or anchored outside the database.
