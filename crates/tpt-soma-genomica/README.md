# tpt-soma-genomica

Molecular-scale genomic support for `tpt-soma`: variant annotation, identifier harmonization (dbSNP rsIDs and HGNC gene symbols), and a variant-harmonization pipeline that writes to the database.

Part of the [`tpt-soma`](https://github.com/tpt-soma/tpt-soma) multi-scale computational physiology platform.

## Status

Pre-release (`0.1.0`, not yet published). Annotation is currently driven by in-memory mapping tables. See [CHANGELOG.md](CHANGELOG.md).

## Overview

Genomica is the molecular scale of the platform: the code and chemistry of the body, starting with variants and genes. This crate takes variants from a sample, attaches annotations, and maps their identifiers to standard ontologies so that results from different sources can be compared.

Variant files are parsed by [`tpt-soma-ingest`](../tpt-soma-ingest). Ontology mapping rules live in [`tpt-soma-harmonize`](../tpt-soma-harmonize).

## Modules

| Module | Purpose |
|--------|---------|
| `annotation` | `VariantAnnotation`, `VariantAnnotationStore`, and `Harmonizer`. |
| `pipeline` | `Pipeline`, a named sequence of steps, and `VariantHarmonizationPipeline`, which runs harmonization and optionally writes to the database. |

## Features

- **Annotation store.** `VariantAnnotationStore` holds annotations keyed by variant ID, with `annotate`, `get`, `len`, and `is_empty`.
- **Identifier harmonization.** `Harmonizer` maps a variant key to a dbSNP rsID (`add_rsid_mapping`, `harmonize_variant`) and a gene symbol to an HGNC ID (`add_gene_mapping`, `harmonize_gene`).
- **Pipeline.** `VariantHarmonizationPipeline::run` applies the harmonization steps to a sample's variants. `with_database` attaches a Postgres pool and sample ID so results are persisted.
- **Step listing.** Each pipeline exposes its ordered steps through `steps()`, which is useful for recording what was run.

## Usage

```rust
use tpt_soma_genomica::Harmonizer;

fn lookup() {
    let mut h = Harmonizer::new();
    h.add_rsid_mapping("chr1:12345:A:G".into(), "rs123456".into());
    h.add_gene_mapping("BRCA1".into(), "HGNC:1100".into());

    assert_eq!(h.harmonize_variant("chr1:12345:A:G").as_deref(), Some("rs123456"));
    assert_eq!(h.harmonize_gene("BRCA1").as_deref(), Some("HGNC:1100"));
}
```

## Testing

```bash
cargo test -p tpt-soma-genomica
```

## Dependencies on other crates

`tpt-soma-core` (database access), `tpt-soma-capability` and `tpt-soma-audit` (access control and audit), `tpt-soma-ingest` (VCF parsing), and `tpt-soma-harmonize` (ontology mapping).

## License

Licensed under either of [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE) at your option.
