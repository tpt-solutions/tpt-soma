# Changelog

All notable changes to `tpt-soma-ingest` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this crate uses [Semantic Versioning](https://semver.org/). Until 1.0.0, minor versions may include breaking changes.

## [Unreleased]

### Added

- `VcfParser` for reading VCF variant files into `VariantRecord` values, with `VcfError`.
- `AnnDataParser` for reading AnnData (`.h5ad`) files into `AnnDataResult`, with `ScRNASeqRecord` and `ScRNASeqMetadata`, and `H5adError`.
- Upload handlers and `router()` for `POST /ingest/vcf` and `POST /ingest/h5ad`.
- Checksum-on-write when uploads are stored in object storage.
- Quarantine for uploads that fail processing: the raw bytes are written under `quarantine/vcf/` or `quarantine/h5ad/`.
- Golden-file tests against `testdata/`, AnnData fixture tests, and integration tests for the upload path.
