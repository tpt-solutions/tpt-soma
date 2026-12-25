# Changelog

All notable changes to `tpt-soma-cytos` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this crate uses [Semantic Versioning](https://semver.org/). Until 1.0.0, minor versions may include breaking changes.

## [Unreleased]

### Added

- `ScanpyOrchestrator` for running a Scanpy script over an input AnnData file, returning a `ScanpyResult`, with `ScanpyError` for failures.
- `ScanpyScriptGenerator::generate_preprocessing_script` for writing a standard, re-runnable preprocessing script.
- `build_cluster_map` for reading `cell_id,cluster` label files, skipping malformed rows.
- `ingest_scanpy_output` and `ingest_expression_matrix` for writing cluster labels and expression matrices to the database.
