//! tpt-soma-sandbox: host API surface for researcher-submitted compute
//! (Phase 4).
//!
//! This crate defines the *host API surface* that researcher-submitted compute
//! must go through, gated by the same capability tokens used everywhere else in
//! `tpt-soma`. The [`ResearcherCompute`] trait is the seam where an execution
//! backend plugs in; the default [`PassthroughCompute`] backend is a no-op used
//! for tests and local development, while the `tpt-wasm-backend` feature
//! provides WASM isolation using the in-house `tpt-wasm` interpreter
//! (`docs/adr/007-deferred-items-status.md` §2.5 describes the original plan).

use thiserror::Error;
use tpt_soma_capability::token::CapabilityToken;

#[derive(Debug, Error)]
pub enum SandboxError {
    #[error("insufficient scope: {0}")]
    InsufficientScope(String),
    #[error("compute error: {0}")]
    Compute(String),
}

pub type Result<T> = std::result::Result<T, SandboxError>;

/// A unit of researcher-submitted compute. The concrete implementation may
/// run WASM via the `tpt-wasm` backend; the trait keeps the host API
/// capability-scoped regardless of backend.
pub trait ResearcherCompute {
    fn run(&self, input: &[u8]) -> Result<Vec<u8>>;
}

/// Execute `op` only if `token` authorizes `required_class` with
/// `required_action` (`read`/`export`; `admin` is also permitted).
pub fn execute_capability_scoped(
    token: &CapabilityToken,
    required_class: &str,
    required_action: &str,
    op: &dyn ResearcherCompute,
    input: &[u8],
) -> Result<Vec<u8>> {
    if token.resource_class != required_class {
        return Err(SandboxError::InsufficientScope(format!(
            "token resource class '{}' != required '{}'",
            token.resource_class, required_class
        )));
    }
    if token.action != required_action && token.action != "admin" {
        return Err(SandboxError::InsufficientScope(format!(
            "token action '{}' != required '{}'",
            token.action, required_action
        )));
    }
    op.run(input)
}

/// Passthrough backend used for tests and local development.
pub struct PassthroughCompute;

impl ResearcherCompute for PassthroughCompute {
    fn run(&self, input: &[u8]) -> Result<Vec<u8>> {
        Ok(input.to_vec())
    }
}

/// Real WASM execution backend (feature `tpt-wasm-backend`).
///
/// Guest modules must follow a minimal, host-agnostic ABI:
/// - export linear `memory`;
/// - export `fn run(input_len: i32) -> i32`: the host writes the request
///   payload into guest memory at [`GUEST_INPUT_PTR`], then calls `run` with
///   the payload length; the guest writes its result into guest memory at
///   [`GUEST_OUTPUT_PTR`] and returns the result length.
///
/// The host reads the result back out of guest memory after `run` returns, so
/// the guest keeps full control of its own allocator and only needs to honor
/// the two fixed memory offsets. This keeps the contract small enough to
/// implement from any guest toolchain (Rust `cdylib` -> `wasm32-unknown-unknown`,
/// C, TinyGo, handwriting WAT, …).
///
/// Guests run in the `tpt-wasm` interpreter tier, never as native code, and
/// each call is limited to [`CALL_DEADLINE`] of wall-clock time.
#[cfg(feature = "tpt-wasm-backend")]
mod tpt_wasm_backend {
    use super::{Result, SandboxError};
    use std::time::Duration;
    use tpt_wasm::{Config, Engine, EngineMode, Value};

    const GUEST_INPUT_PTR: u64 = 1024;
    const GUEST_OUTPUT_PTR: u64 = 2048;

    /// Wall-clock limit for one guest call. Researcher code is untrusted, so a
    /// non-terminating guest must not hold a request open.
    pub const CALL_DEADLINE: Duration = Duration::from_secs(5);

    /// A validated WASM module plus the engine it runs on.
    ///
    /// Each call instantiates the module afresh, so guest state is isolated
    /// per invocation.
    pub struct TptWasmCompute {
        engine: Engine,
        wasm: Vec<u8>,
    }

    fn compute_error(context: &str, err: impl std::fmt::Debug) -> SandboxError {
        SandboxError::Compute(format!("{context}: {err:?}"))
    }

    impl TptWasmCompute {
        /// Validate `wasm` (a WASM binary) and build an executable backend.
        ///
        /// The binary must already be compiled: WAT text is not accepted.
        pub fn new(wasm: &[u8]) -> Result<Self> {
            let config = Config {
                engine_mode: EngineMode::Micro,
                max_call_time: Some(CALL_DEADLINE),
                ..Config::default()
            };
            let engine =
                Engine::new(config).map_err(|e| compute_error("failed to create engine", e))?;
            // Instantiate once here so a malformed module fails at construction.
            engine
                .instantiate_bytes(wasm)
                .map_err(|e| compute_error("failed to load guest", e))?;
            Ok(Self {
                engine,
                wasm: wasm.to_vec(),
            })
        }

        /// Load and validate a guest WASM module from `path`.
        pub fn from_file(path: &std::path::Path) -> Result<Self> {
            let bytes = std::fs::read(path)
                .map_err(|e| SandboxError::Compute(format!("failed to read guest: {e}")))?;
            Self::new(&bytes)
        }
    }

    impl super::ResearcherCompute for TptWasmCompute {
        fn run(&self, input: &[u8]) -> Result<Vec<u8>> {
            let mut instance = self
                .engine
                .instantiate_bytes(&self.wasm)
                .map_err(|e| compute_error("failed to instantiate guest", e))?;

            instance
                .write_memory("memory", GUEST_INPUT_PTR, input)
                .map_err(|e| compute_error("failed to write guest input", e))?;

            let input_len = i32::try_from(input.len())
                .map_err(|_| SandboxError::Compute("guest input exceeds i32 length".into()))?;
            let results = instance
                .call("run", vec![Value::I32(input_len)])
                .map_err(|e| compute_error("guest 'run' failed", e))?;
            let out_len = match results.as_slice() {
                [Value::I32(n)] if *n >= 0 => *n as usize,
                other => {
                    return Err(SandboxError::Compute(format!(
                        "guest 'run' returned unexpected result: {other:?}"
                    )));
                }
            };

            instance
                .read_memory("memory", GUEST_OUTPUT_PTR, out_len)
                .map_err(|e| compute_error("failed to read guest output", e))
        }
    }
}

#[cfg(feature = "tpt-wasm-backend")]
pub use tpt_wasm_backend::{CALL_DEADLINE, TptWasmCompute};

#[cfg(test)]
mod tests {
    use super::*;
    use tpt_soma_capability::token::CapabilityToken;

    fn tok(class: &str, action: &str) -> CapabilityToken {
        CapabilityToken {
            subject: "r".into(),
            resource_class: class.into(),
            cohort_scope: vec!["*".into()],
            action: action.into(),
            expiry: u64::MAX,
            nonce: vec![],
            signature: vec![],
            graph_scope: None,
        }
    }

    #[test]
    fn test_scoped_execution_allows_matching_token() {
        let out = execute_capability_scoped(
            &tok("simulation_output", "export"),
            "simulation_output",
            "export",
            &PassthroughCompute,
            b"x",
        )
        .unwrap();
        assert_eq!(out, b"x");
    }

    #[test]
    fn test_scoped_execution_rejects_wrong_class() {
        let err = execute_capability_scoped(
            &tok("genomic_variant", "read"),
            "simulation_output",
            "export",
            &PassthroughCompute,
            b"x",
        );
        assert!(err.is_err());
    }

    #[cfg(feature = "tpt-wasm-backend")]
    mod tpt_wasm_tests {
        use super::*;

        // Binary modules, compiled from the WAT sources noted on each
        // constant. The WAT is kept as the reviewable source of truth.

        /// Guest that reverses its input, proving real execution (not a
        /// passthrough): host writes at 1024, guest writes the result at 2048
        /// and returns the length.
        ///
        /// Source WAT: `(module (memory (export "memory") 2)` with `run(len)`
        /// copying byte `i` from 1024+i to 2048+(len-1-i) in a loop, then
        /// returning `len`.
        const REVERSE_WASM: &[u8] = &[
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x06, 0x01, 0x60, 0x01, 0x7f,
            0x01, 0x7f, 0x03, 0x02, 0x01, 0x00, 0x05, 0x03, 0x01, 0x00, 0x02, 0x07, 0x10, 0x02,
            0x06, 0x6d, 0x65, 0x6d, 0x6f, 0x72, 0x79, 0x02, 0x00, 0x03, 0x72, 0x75, 0x6e, 0x00,
            0x00, 0x0a, 0x42, 0x01, 0x40, 0x01, 0x03, 0x7f, 0x41, 0x00, 0x21, 0x01, 0x02, 0x40,
            0x03, 0x40, 0x20, 0x01, 0x20, 0x00, 0x4e, 0x0d, 0x01, 0x41, 0x80, 0x08, 0x20, 0x01,
            0x6a, 0x21, 0x02, 0x41, 0x80, 0x10, 0x20, 0x00, 0x41, 0x01, 0x6b, 0x20, 0x01, 0x6b,
            0x6a, 0x21, 0x03, 0x20, 0x03, 0x20, 0x02, 0x2d, 0x00, 0x00, 0x3a, 0x00, 0x00, 0x20,
            0x01, 0x41, 0x01, 0x6a, 0x21, 0x01, 0x0c, 0x00, 0x0b, 0x0b, 0x20, 0x00, 0x0b, 0x00,
            0x2d, 0x04, 0x6e, 0x61, 0x6d, 0x65, 0x02, 0x15, 0x01, 0x00, 0x04, 0x00, 0x03, 0x6c,
            0x65, 0x6e, 0x01, 0x01, 0x69, 0x02, 0x03, 0x73, 0x72, 0x63, 0x03, 0x03, 0x64, 0x73,
            0x74, 0x03, 0x0f, 0x01, 0x00, 0x02, 0x00, 0x04, 0x64, 0x6f, 0x6e, 0x65, 0x01, 0x04,
            0x6c, 0x6f, 0x6f, 0x70,
        ];

        /// Module with `memory` but no `run` export.
        ///
        /// Source WAT: `(module (memory (export "memory") 1))`
        const NO_RUN_WASM: &[u8] = &[
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x05, 0x03, 0x01, 0x00, 0x01, 0x07,
            0x0a, 0x01, 0x06, 0x6d, 0x65, 0x6d, 0x6f, 0x72, 0x79, 0x02, 0x00,
        ];

        /// `run` loops forever; the call deadline must stop it.
        ///
        /// Source WAT: `(module (memory (export "memory") 1)
        /// (func (export "run") (param i32) (result i32) (loop $l (br $l)) (i32.const 0)))`
        const SPIN_WASM: &[u8] = &[
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x06, 0x01, 0x60, 0x01, 0x7f,
            0x01, 0x7f, 0x03, 0x02, 0x01, 0x00, 0x05, 0x03, 0x01, 0x00, 0x01, 0x07, 0x10, 0x02,
            0x06, 0x6d, 0x65, 0x6d, 0x6f, 0x72, 0x79, 0x02, 0x00, 0x03, 0x72, 0x75, 0x6e, 0x00,
            0x00, 0x0a, 0x0b, 0x01, 0x09, 0x00, 0x03, 0x40, 0x0c, 0x00, 0x0b, 0x41, 0x00, 0x0b,
            0x00, 0x0d, 0x04, 0x6e, 0x61, 0x6d, 0x65, 0x03, 0x06, 0x01, 0x00, 0x01, 0x00, 0x01,
            0x6c,
        ];

        #[test]
        fn tpt_wasm_backend_executes_guest_and_reverses() {
            let backend = TptWasmCompute::new(REVERSE_WASM).unwrap();
            let out = execute_capability_scoped(
                &tok("simulation_output", "export"),
                "simulation_output",
                "export",
                &backend,
                b"abc",
            )
            .unwrap();
            assert_eq!(out, b"cba");
        }

        #[test]
        fn tpt_wasm_backend_handles_empty_input() {
            let backend = TptWasmCompute::new(REVERSE_WASM).unwrap();
            let out = execute_capability_scoped(
                &tok("simulation_output", "export"),
                "simulation_output",
                "export",
                &backend,
                b"",
            )
            .unwrap();
            assert_eq!(out, b"");
        }

        #[test]
        fn tpt_wasm_backend_rejects_wrong_class_through_host_gate() {
            let backend = TptWasmCompute::new(REVERSE_WASM).unwrap();
            let err = execute_capability_scoped(
                &tok("genomic_variant", "read"),
                "simulation_output",
                "export",
                &backend,
                b"abc",
            );
            assert!(err.is_err());
        }

        #[test]
        fn tpt_wasm_backend_errors_on_missing_run_export() {
            let backend = TptWasmCompute::new(NO_RUN_WASM).unwrap();
            let err = execute_capability_scoped(
                &tok("simulation_output", "export"),
                "simulation_output",
                "export",
                &backend,
                b"abc",
            );
            assert!(err.is_err());
        }

        #[test]
        fn tpt_wasm_backend_rejects_malformed_module() {
            assert!(TptWasmCompute::new(b"\x00asm\x01\x00\x00\x00\xff").is_err());
        }

        #[test]
        fn tpt_wasm_backend_stops_non_terminating_guest() {
            let backend = TptWasmCompute::new(SPIN_WASM).unwrap();
            let err = backend.run(b"abc");
            assert!(matches!(err, Err(SandboxError::Compute(_))));
        }
    }
}
