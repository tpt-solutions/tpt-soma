# Changelog

All notable changes to `tpt-soma-simulacrum` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this crate uses [Semantic Versioning](https://semver.org/). Until 1.0.0, minor versions may include breaking changes.

## [Unreleased]

### Added

- `OdeSystem` trait with explicit Euler (`euler_step`) and classical Runge-Kutta 4 (`rk4_step`) steppers, and `integrate` for running a system over a time span.
- `solve_1d_diffusion` for a 1D diffusion PDE.
- PK/PD models: `OralOneCompartment` (absorption, distribution, elimination) and `InsulinGlucose`.
- Cross-talk solver: `CrossTalkSystem`, `OsNode`, and `OsEdge` for coupled Ontological Soma Graph nodes, with `build_adipose_igf1_breast` as the reference system.
- Digital-twin calibration: `ParametricOde`, `simulate_parametric`, `sse`, and `calibrate`, which fits parameters by gradient descent.
- Persistence of simulation runs, parameter sets, calibration targets, and outputs (`insert_*`, `get_simulation_outputs`).
- Mirroring of simulation outputs into Chronos (`mirror_outputs_to_chronos`) and of runs into Plexus (`mirror_run_to_plexus`).
- `SimulacrumError` and `Result` alias at the crate root.
- End-to-end test of the cross-talk system (`tests/systemic_e2e.rs`).

### Known limitations

- The solvers use floating-point arithmetic. Exact or rational arithmetic for flux calculations is planned and not yet implemented.
- Calibration finds a local minimum, so results depend on the starting parameters.
