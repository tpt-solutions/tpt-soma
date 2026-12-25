# tpt-soma-capability

A custom Ed25519-signed capability-token cryptosystem for `tpt-soma`. Tokens grant a named subject access to one data class, within specific cohorts, for one action, until an expiry time.

Part of the [`tpt-soma`](https://github.com/tpt-soma/tpt-soma) multi-scale computational physiology platform.

## Status

Pre-release (`0.1.0`, not yet published). See [CHANGELOG.md](CHANGELOG.md).

## Overview

A researcher cannot query a patient's genomic data unless they hold a cryptographically verified token for that cohort and data class. This crate defines what a token is, how it is signed and verified, how it can be narrowed, and how it can be revoked.

The design is recorded in `docs/adr/002-custom-capability-tokens.md` at the repository root.

## Token contents

A `CapabilityToken` carries:

| Field | Meaning |
|-------|---------|
| `subject` | The researcher or service the token was issued to |
| `resource_class` | The data class, for example `genomic_variant` or `phi_demographic` |
| `cohort_scope` | The cohorts the token covers |
| `action` | The permitted action, for example `read`, `export`, or `admin` |
| `expiry` | Expiry as a Unix timestamp |
| `nonce` | Random value used for revocation |
| `signature` | Ed25519 signature over the payload |
| `graph_scope` | Optional list of OSG node or edge IDs the token may traverse |

## Features

- **Signing and verification.** `CapabilityToken::sign` signs with any `SigningBackend`. `verify` checks the signature against a verifying key. `is_expired` checks the expiry.
- **Attenuation.** `AttenuatedToken::derive_child` produces a child token with a narrower scope. A child can never exceed its parent's scope. HMAC-chained caveats bind each step.
- **Data-class registry.** `DataClassRegistry` holds the extensible taxonomy of data classes. It is seeded per phase with `seed_phase0`, `seed_phase2`, `seed_phase3`, and `seed_phase4`, and mirrored into the `data_class_registry` table by migration.
- **Revocation.** `RevocationList` keys revoked tokens by nonce. It is checked by the API's capability middleware.
- **Key backends.** `LocalSigningBackend` uses a local key file, suitable for development. `KmsSigningBackend` is a trait for external key management (AWS KMS, Vault, Azure Key Vault, HSMs). `KmsSigningBackendStub` is a placeholder until a provider is chosen.

## Usage

```rust
use tpt_soma_capability::{CapabilityToken, LocalSigningBackend};

let backend = LocalSigningBackend::generate();
let verifying_key = backend.verifying_key();

let token = CapabilityToken {
    subject: "researcher-1".into(),
    resource_class: "genomic_variant".into(),
    cohort_scope: vec!["cohort-a".into()],
    action: "read".into(),
    expiry: u64::MAX,
    nonce: vec![0u8; 32],
    signature: Vec::new(),
    graph_scope: None,
};

let signed = CapabilityToken::sign(&backend, token);
assert!(signed.verify(&verifying_key));
```

## Command-line tool

The `tpt-soma-capability` binary (`src/bin/issue_token.rs`) provides:

- `gen-key`: generate a signing key file for development.
- `issue`: issue a token for a named researcher, cohort, and data class.
- `list-classes`: list the registered data classes.
- `revoke`: add a token's nonce to the revocation list.

## Security notes

- Forged signatures and expired tokens are rejected. Both are covered by unit tests.
- Attenuation cannot widen scope. Tests verify that an attenuated token cannot exceed its parent.
- Signing keys must not be committed. Use a KMS or HSM backend in any non-development deployment.

## Testing

```bash
cargo test -p tpt-soma-capability
```

`tests/token_tests.rs` covers issuance, verification, expiry, attenuation, and revocation.

## License

Licensed under either of [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE) at your option.
