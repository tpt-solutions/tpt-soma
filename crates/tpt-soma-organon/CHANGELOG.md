# Changelog

All notable changes to `tpt-soma-organon` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this crate uses [Semantic Versioning](https://semver.org/). Until 1.0.0, minor versions may include breaking changes.

## [Unreleased]

### Added

- Clinical calculators: `ejection_fraction`, `gfr_ckd_epi_2021`, `PulmonaryFunction` interpretation, and `LiverPanel` interpretation with AST/ALT ratio.
- Versioned `ReferenceRanges` loaded from `config/`, with `check` returning `ReferenceStatus` (`Low`, `Normal`, `High`, `Unknown`).
- FHIR parsing for Patient, Observation, and Condition resources, and LOINC code handling for organ-function panels.
- CSV ingestion of organ-function records (`parse_organ_function_csv`, `csv_to_clinical_observation`).
- DICOM metadata parsing and validation, and object key generation for imaging files.
- `OrganSystemGraph` with organ nodes and cross-organ coupling edges, neighbor and path queries, `cascade_risk`, and `simulate_cascade`.
- Storage helpers for clinical observations, FHIR payloads, and organ imaging records.
- Golden-file tests for calculators and ingestion.
