# Changelog

All notable changes to `tpt-soma-genomica` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this crate uses [Semantic Versioning](https://semver.org/). Until 1.0.0, minor versions may include breaking changes.

## [Unreleased]

### Added

- `VariantAnnotation` and `VariantAnnotationStore`, keyed by variant ID.
- `Harmonizer` for mapping variant keys to dbSNP rsIDs and gene symbols to HGNC IDs.
- `Pipeline`, a named sequence of steps whose steps can be listed.
- `VariantHarmonizationPipeline`, which runs harmonization over a sample's variants and, when given a database pool and sample ID, persists the results.
- `PipelineError` for pipeline failures.
