# tpt-soma-harmonize

Deterministic ontology mapping for `tpt-soma`, with a human-in-the-loop review queue. Local identifiers are mapped to standard ontologies: dbSNP rsIDs, HGNC gene symbols, LOINC codes, and SNOMED CT terms.

Part of the [`tpt-soma`](https://github.com/tpt-soma/tpt-soma) multi-scale computational physiology platform.

## Status

Pre-release (`0.1.0`, not yet published). See [CHANGELOG.md](CHANGELOG.md).

## Overview

Data arrives with local codes, and `tpt-soma` needs standard ones. This crate applies a mapping table to each incoming identifier. Identifiers that the table does not cover are not guessed. They go into a review queue, where a person resolves them. The resolved answers are then written back into the table.

The mapping is deterministic: the same table and input always give the same output. Fuzzy or LLM-assisted matching, described in the system design, is not implemented in this crate. Any such suggestion would go through the same review queue.

## Ontologies

`OntologySource` identifies the target:

| Variant | Ontology |
|---------|----------|
| `DbSNP` | dbSNP variant identifiers (rsIDs) |
| `HGNC` | HGNC gene symbols |
| `LOINC` | LOINC codes for clinical observations |
| `SNOMED` | SNOMED CT clinical terms |

## Modules

| Module | Purpose |
|--------|---------|
| `mapping` | `MappingEntry` and `MappingTable`, a multi-ontology table with source information on each entry. |
| `review` | `ReviewQueue` and `Unmapped`, the pending items waiting for a person to resolve. |
| `io` | JSON persistence for tables and queues, and CSV import and export for review. |

## Review workflow

1. Map identifiers with the table. Anything unmapped is added to the `ReviewQueue`.
2. Export the queue with `export_queue_to_csv`. Each row has `identifier,source,resolved_mapping`, with the last column left blank.
3. A reviewer fills in `resolved_mapping`.
4. Import the file with `import_csv_mappings`. Each non-empty mapping is applied to the table and removed from the queue. The function returns how many mappings it applied.

The `review-cli` binary (`src/bin/review_cli.rs`) runs these steps from the command line.

## Usage

```rust
use tpt_soma_harmonize::{MappingTable, ReviewQueue};
use tpt_soma_harmonize::io::{load_mapping_table, save_mapping_table};

fn persist(path: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    let table = load_mapping_table(path)?;
    // ... apply mappings ...
    save_mapping_table(path, &table)?;
    Ok(())
}
```

`load_mapping_table` and `load_queue` return an empty value when the file does not exist, so first-run setup needs no special case.

## Errors

`HarmonizeError` covers mapping and review errors, plus wrapped database, I/O, JSON, and CSV errors.

## Testing

```bash
cargo test -p tpt-soma-harmonize
```

## License

Licensed under either of [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE) at your option.
