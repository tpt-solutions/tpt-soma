# tpt-soma-cytos

Single-cell RNA-seq support for `tpt-soma`: orchestration of Scanpy preprocessing and clustering, ingestion of cluster labels and expression matrices into storage, and the cellular and tissue scale of the platform.

Part of the [`tpt-soma`](https://github.com/tpt-soma/tpt-soma) multi-scale computational physiology platform.

## Status

Pre-release (`0.1.0`, not yet published). See [CHANGELOG.md](CHANGELOG.md).

## Overview

Cytos covers the cellular scale: which cell types and states are present in a tissue sample. The Python analysis itself runs in Scanpy. This crate runs those scripts, reads their output, and stores the results in the Keystone database so they can be queried alongside other data.

Input is 10x-style data in AnnData (`.h5ad`) form. Parsing of that format is handled by [`tpt-soma-ingest`](../tpt-soma-ingest).

## Modules

| Module | Purpose |
|--------|---------|
| `scanpy` | `ScanpyOrchestrator` runs a Scanpy script over an input file, and `ScanpyScriptGenerator` writes a standard preprocessing script. |
| `storage` | Parses cluster-label CSVs and ingests Scanpy output and expression matrices into the database. |

## Features

- **`ScanpyOrchestrator::new(script_path)`** and **`run(input, output)`** execute a Scanpy script and return a `ScanpyResult`. Failures are reported as `ScanpyError`.
- **`ScanpyScriptGenerator::generate_preprocessing_script`** writes a reproducible preprocessing script, so the analysis that produced a result can be re-run.
- **`build_cluster_map`** reads a `cell_id,cluster` CSV into a map. Rows that fail to decode are skipped rather than aborting the whole ingest.
- **`ingest_scanpy_output`** and **`ingest_expression_matrix`** write results to Postgres.

## Usage

```rust
use tpt_soma_cytos::scanpy::ScanpyOrchestrator;

fn cluster(input: &str, output: &str) -> Result<(), Box<dyn std::error::Error>> {
    let orchestrator = ScanpyOrchestrator::new("scripts/preprocess.py");
    let result = orchestrator.run(input, output)?;
    println!("{result:?}");
    Ok(())
}
```

## Requirements

- Python with `scanpy` and `anndata` installed, available on `PATH`, for running the orchestrator.

## Testing

```bash
cargo test -p tpt-soma-cytos
```

## Dependencies on other crates

`tpt-soma-core` (database access), `tpt-soma-capability` and `tpt-soma-audit` (access control and audit), `tpt-soma-ingest` (AnnData parsing), and `tpt-soma-harmonize` (cell-type and identifier mapping).

## License

Licensed under either of [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE) at your option.
