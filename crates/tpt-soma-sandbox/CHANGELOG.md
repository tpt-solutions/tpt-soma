# Changelog

All notable changes to `tpt-soma-sandbox` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this crate uses [Semantic Versioning](https://semver.org/). Until 1.0.0, minor versions may include breaking changes.

## [Unreleased]

### Added

- `ResearcherCompute` trait: the seam where an execution backend plugs in.
- `execute_capability_scoped`, which checks the token's resource class and action before invoking any backend. `admin` tokens are permitted for any action.
- `PassthroughCompute` backend for tests and local development. It does not isolate anything.
- `SandboxError` with `InsufficientScope` and `Compute` variants.
- Feature `wasmtime-backend`, which adds `WasmtimeCompute`: a WebAssembly backend that compiles a guest module once and runs each call in a fresh store.
- A documented guest ABI: the guest exports `memory` and `run(input_len) -> output_len`, with input at offset 1024 and output at offset 2048.
