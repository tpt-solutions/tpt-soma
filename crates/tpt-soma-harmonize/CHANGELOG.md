# Changelog

All notable changes to `tpt-soma-harmonize` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this crate uses [Semantic Versioning](https://semver.org/). Until 1.0.0, minor versions may include breaking changes.

## [Unreleased]

### Added

- `OntologySource` with DbSNP, HGNC, LOINC, and SNOMED targets.
- `MappingEntry` and `MappingTable` for deterministic, multi-ontology identifier mapping.
- `ReviewQueue` and `Unmapped` for identifiers that the table cannot resolve, to be decided by a reviewer.
- JSON persistence (`load_mapping_table`, `save_mapping_table`, `load_queue`, `save_queue`). Loading a missing file returns an empty value.
- CSV export of the review queue (`export_queue_to_csv`) and import of reviewer decisions (`import_csv_mappings`), which returns the number of mappings applied.
- `review-cli` binary for running the review workflow from the command line.
- `HarmonizeError` covering mapping, review, database, I/O, JSON, and CSV failures.
