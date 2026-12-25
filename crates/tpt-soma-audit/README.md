# tpt-soma-audit

An append-only, hash-chained compliance audit ledger for `tpt-soma`, with chain-integrity verification and cohort access reporting.

Part of the [`tpt-soma`](https://github.com/tpt-soma/tpt-soma) multi-scale computational physiology platform.

## Status

Pre-release (`0.1.0`, not yet published). See [CHANGELOG.md](CHANGELOG.md).

## Overview

Every access to protected research data is recorded here. Each event's hash commits to the previous event's hash, so any later edit, deletion, or reordering breaks the chain and is detected by verification.

The ledger stores metadata only: actor, data class, action, cohort or sample scope, timestamp, query fingerprint, and outcome. Raw PHI values never enter the ledger.

The ledger is a custom build. It is independent of Keystone's Mirror component and of `tpt-archon`, because neither fit researcher-facing audit requirements.

## Hash chain

Each row is written as:

```
row_hash = H(prev_row_hash || event_payload)
```

Verification recomputes the chain from the first event and reports the first mismatch it finds.

## Features

- **`AuditLedger`**: appends events to the Postgres-backed table and reads back the tail hash.
- **`AuditEvent`**: the event schema.
- **`verify_chain`**: verifies a ledger stored in Postgres.
- **`verify_chain_in_memory`**: verifies a slice of events without a database, for tests and offline checks.
- **`ComplianceReporter`**: produces cohort access reports, for example who accessed a cohort between two dates.
- **Jobs**: `run_integrity_check` and `generate_compliance_report` wrap the above for scheduled use.
- **`audit-cli` binary**: the command-line interface for verification and reporting.

## Usage

```rust
use tpt_soma_audit::AuditEvent;
use tpt_soma_audit::integrity::verify_chain_in_memory;

fn check(events: &[AuditEvent]) {
    let report = verify_chain_in_memory(events);
    println!("{report:?}");
}
```

Database-backed verification and reporting:

```bash
audit-cli verify-chain
audit-cli cohort-access --cohort <COHORT> --from <DATE> --to <DATE>
```

## Current limitations

- A chain mismatch is reported as a diagnostic. There is no alerting integration yet.
- The ledger stores events in Postgres. Tamper-evidence depends on the chain itself plus database access controls. Periodic export or anchoring of the head hash is not implemented.

## Testing

```bash
cargo test -p tpt-soma-audit
```

`tests/integrity_tests.rs` covers chain verification, including detection of modified events.

## License

Licensed under either of [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE) at your option.
