# Changelog

All notable changes to `tpt-soma-sandbox` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this crate uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `TptWasmCompute` backend behind the `tpt-wasm-backend` feature, loading WASM binaries from a file or from memory, with a 5-second per-call deadline. Uses the `tpt-wasm` interpreter tier (no native JIT).

### Changed

- Replaced the `wasmtime` backend (`wasmtime-backend` feature) with `tpt-wasm`. Wasmtime's Apache-2.0 WITH LLVM-exception crates are not on the license allow list, so the feature is now license-clean.

## Initial development

### Added

- `ResearcherCompute` trait, `execute_capability_scoped` capability gate, and `PassthroughCompute` for tests and local development. (2026-08-08)

### Changed

- Dual MIT OR Apache-2.0 licensing. (2026-08-08)
