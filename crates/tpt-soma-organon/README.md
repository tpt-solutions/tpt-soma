# tpt-soma-organon

Organ-function support for `tpt-soma`: clinical calculators (ejection fraction, eGFR, pulmonary and liver interpretation), FHIR and CSV ingestion of clinical observations, organ imaging metadata, and the cross-organ coupling graph used to trace how dysfunction in one organ cascades to others.

Part of the [`tpt-soma`](https://github.com/tpt-soma/tpt-soma) multi-scale computational physiology platform.

## Status

Pre-release (`0.1.0`, not yet published). See [CHANGELOG.md](CHANGELOG.md).

## Overview

Organon is the organ scale: the function and dysfunction of individual organ systems. It builds on the genomic and single-cell foundation and uses [`tpt-soma-chronos`](../tpt-soma-chronos) for longitudinal organ-function data.

## Modules

| Module | Purpose |
|--------|---------|
| `calculator` | Clinical calculators and their interpretations, plus a versioned reference-range table. |
| `ingestion` | FHIR Patient, Observation, and Condition parsing, and CSV ingestion of organ-function records. |
| `imaging` | DICOM metadata parsing and validation, and object key generation for imaging files in object storage. |
| `organ_system` | `OrganSystemGraph`: organ nodes, coupling edges, neighbor and path queries, risk scores, and cascade simulation. |
| `organ_systems` | Predefined organ-system definitions. |
| `storage` | Writes clinical observations, FHIR payloads, and imaging records to the database. |

## Calculators

| Function | Output |
|----------|--------|
| `ejection_fraction(edv, esv)` | Ejection fraction from end-diastolic and end-systolic volumes. |
| `gfr_ckd_epi_2021(creatinine, age, is_female, is_black)` | eGFR using the CKD-EPI 2021 equation. |
| `PulmonaryFunction::new(fev1, fvc, pef)` and `interpret()` | Pulmonary function interpretation. |
| `LiverPanel::new(alt, ast, alp, ggt, bili)`, `ast_alt_ratio()`, and `interpret()` | Liver panel interpretation. |
| `ReferenceRanges::check(test, value)` | A `ReferenceStatus` of `Low`, `Normal`, `High`, or `Unknown` (no range configured for that test), against the configured ranges. |

## Usage

```rust
use tpt_soma_organon::calculator::{ejection_fraction, gfr_ckd_epi_2021};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ef = ejection_fraction(120.0, 50.0)?;
    let egfr = gfr_ckd_epi_2021(1.0, 55, false, false)?;
    println!("EF: {ef:.1}%  eGFR: {egfr:.1} mL/min/1.73m²");
    Ok(())
}
```

## Ingestion

- `parse_fhir_observation` and `parse_fhir_condition` convert FHIR R4-style resources into `ClinicalObservation` and `ClinicalCondition`. Both use LOINC codes where available.
- `parse_organ_function_csv` reads organ-function CSV exports. `csv_to_clinical_observation` converts each row.
- Reference ranges are loaded from `config/`, so thresholds can be changed without recompiling.

## Organ-system graph

`OrganSystemGraph` models organs as nodes and `CrossOrganCoupling` edges, each with a `CouplingType` and an `EvidenceLevel`. The graph supports:

- neighbor lookup and path finding between organs,
- `cascade_risk`, which scores how far dysfunction in a source organ is likely to reach within a number of hops,
- `simulate_cascade`, which returns the `DysfunctionCascade` for a source organ.

The `/api/v1/organ-system-graph` and `/cascade` endpoints in [`tpt-soma-api`](../tpt-soma-api) expose this graph.

## Testing

```bash
cargo test -p tpt-soma-organon
```

`tests/golden_file_tests.rs` checks calculator and ingestion output against reference values.

## Dependencies on other crates

`tpt-soma-core`, `tpt-soma-capability`, `tpt-soma-audit`, `tpt-soma-harmonize` (LOINC mapping), and `tpt-soma-chronos`.

## License

Licensed under either of [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE) at your option.
