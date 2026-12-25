# Changelog

All notable changes to `tpt-soma-capability` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this crate uses [Semantic Versioning](https://semver.org/). Until 1.0.0, minor versions may include breaking changes.

## [Unreleased]

### Added

- `CapabilityToken` with subject, resource class, cohort scope, action, expiry, nonce, signature, and optional graph scope.
- Ed25519 signing and verification (`CapabilityToken::sign`, `verify`, `is_expired`).
- `SigningBackend` trait with `LocalSigningBackend` for development key files.
- `KmsSigningBackend` trait and `KmsSigningBackendStub` placeholder for external key management.
- Attenuation (`AttenuatedToken::derive_child`) that can narrow but never widen a parent token's scope, with HMAC-chained caveats.
- `DataClassRegistry` with per-phase seeding (`seed_phase0`, `seed_phase2`, `seed_phase3`, `seed_phase4`).
- `RevocationList` keyed by token nonce.
- `tpt-soma-capability` binary with `gen-key`, `issue`, `list-classes`, and `revoke` subcommands.
- Unit tests for forged signatures, expiry, attenuation scope, and revocation.

### Known limitations

- The KMS backend is a stub. No external key-management provider is wired in yet.
- Revocation state is held in memory by `RevocationList`. Persistence is handled by the caller.
