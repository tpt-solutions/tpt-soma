# tpt-soma-ingest

Ingestion parsers for `tpt-soma`: VCF variant files and AnnData/h5ad single-cell files, with checksum-on-write storage and quarantine for files that fail validation.

Part of the [`tpt-soma`](https://github.com/tpt-soma/tpt-soma) multi-scale computational physiology platform.

## Status

Pre-release (`0.1.0`, not yet published). See [CHANGELOG.md](CHANGELOG.md).

## Overview

Ingestion is the outer edge of the platform. Raw files come in from labs and sequencing pipelines, and this crate parses them into records that the rest of the platform can use. Every upload is checksummed when written to object storage. A file that fails parsing is moved to a quarantine bucket rather than discarded or partially loaded.

The ingestion stack is source-agnostic: the same code path handles real protected data and public reference data.

## Modules

| Module | Purpose |
|--------|---------|
| `vcf` | `VcfParser` reads VCF files into `VariantRecord` values. |
| `h5ad` | `AnnDataParser` reads AnnData files into `AnnDataResult`, with `ScRNASeqRecord` and `ScRNASeqMetadata` for each cell or sample. |
| `endpoint` | Axum handlers and a `router()` for the upload endpoints. |

## Upload endpoints

`router()` mounts:

- `POST /ingest/vcf`
- `POST /ingest/h5ad`

The API server mounts these under its `/api/v1` prefix (see [`tpt-soma-api`](../tpt-soma-api)).

## Usage

```rust
use tpt_soma_ingest::VcfParser;

fn read_variants(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let records = VcfParser::new(path).parse()?;
    println!("parsed {} variant records", records.len());
    Ok(())
}
```

`AnnDataParser::new(path).parse()` follows the same pattern and returns an `AnnDataResult`, which exposes `n_cells()`, `n_genes()`, and `n_records()`.

## Error handling

Parsing failures are reported as `VcfError` or `H5adError`. `AppError` covers the HTTP layer. When an upload fails, the raw bytes are written to a `quarantine/` prefix in object storage (`quarantine/vcf/` or `quarantine/h5ad/`) and the response reports where they were stored.

## Testing

```bash
cargo test -p tpt-soma-ingest
```

- `tests/golden_file_tests.rs` checks parser output against reference files in `testdata/`.
- `tests/h5ad_fixture_tests.rs` checks AnnData parsing against fixtures.
- `tests/integration_tests.rs` covers the end-to-end upload path.

## Dependencies on other crates

`tpt-soma-core` for object storage and database access.

## License

Licensed under either of [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE) at your option.
