# tpt-soma-sandbox

The host API surface for researcher-submitted compute in `tpt-soma`. Compute runs only when the caller's capability token authorizes the data class and action, and an optional WebAssembly backend isolates the guest code.

Part of the [`tpt-soma`](https://github.com/tpt-soma/tpt-soma) multi-scale computational physiology platform.

## Status

Pre-release (`0.1.0`, not yet published). The default backend is a passthrough for tests and local development and does not isolate anything. Real isolation requires the `wasmtime-backend` feature. See [CHANGELOG.md](CHANGELOG.md).

## Overview

The platform's design principle is to move compute to the data rather than data to the compute. Researchers submit code that runs next to the data, so that code must be contained and must respect the same access rules as any other request.

This crate provides that boundary:

- `ResearcherCompute` is the trait an execution backend implements.
- `execute_capability_scoped` checks the token before it calls any backend.
- `WasmtimeCompute` (behind a feature flag) runs a WebAssembly guest in a fresh store for each call.

## Authorization

`execute_capability_scoped(token, required_class, required_action, op, input)` allows the call only when:

- the token's `resource_class` equals `required_class`, and
- the token's `action` equals `required_action`, or is `admin`.

Otherwise it returns `SandboxError::InsufficientScope` and the backend is never invoked.

## Backends

| Backend | Feature | Isolation |
|---------|---------|-----------|
| `PassthroughCompute` | default | None. Returns its input unchanged. For tests and local development only. |
| `WasmtimeCompute` | `wasmtime-backend` | WebAssembly sandbox via `wasmtime`. Each call gets its own `Store`, so guest state does not persist between calls. |

## WASM guest contract

Guest modules follow a small ABI that any guest toolchain can satisfy:

- Export a linear memory named `memory`.
- Export `run(input_len: i32) -> i32`.
- The host writes the request into guest memory at offset `1024`, calls `run` with the payload length, and reads the result from offset `2048`. `run` returns the result length.

Guests can be written in Rust (`cdylib` targeting `wasm32-unknown-unknown`), C, TinyGo, or WAT.

## Usage

```rust
use tpt_soma_capability::CapabilityToken;
use tpt_soma_sandbox::{execute_capability_scoped, PassthroughCompute};

fn run(token: &CapabilityToken) -> Result<Vec<u8>, tpt_soma_sandbox::SandboxError> {
    execute_capability_scoped(token, "genomic_variant", "read", &PassthroughCompute, b"request")
}
```

With the feature enabled:

```toml
tpt-soma-sandbox = { version = "0.1.0", features = ["wasmtime-backend"] }
```

```rust
use tpt_soma_sandbox::{ResearcherCompute, WasmtimeCompute};

fn run_guest(wasm: &std::path::Path) -> Result<(), tpt_soma_sandbox::SandboxError> {
    let guest = WasmtimeCompute::from_file(wasm)?;
    let output = guest.run(b"request")?;
    println!("{} bytes returned", output.len());
    Ok(())
}
```

## Testing

```bash
cargo test -p tpt-soma-sandbox
cargo test -p tpt-soma-sandbox --features wasmtime-backend
```

## Dependencies on other crates

`tpt-soma-capability`.

## License

Licensed under either of [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE) at your option.
