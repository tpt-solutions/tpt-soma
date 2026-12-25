# tpt-soma-simulacrum

The computational-physiology core of `tpt-soma`: an ODE and PDE solver framework, pharmacokinetic and pharmacodynamic (PK/PD) models, a cross-talk solver for the Ontological Soma Graph, and digital-twin calibration by gradient descent.

Part of the [`tpt-soma`](https://github.com/tpt-soma/tpt-soma) multi-scale computational physiology platform.

## Status

Pre-release (`0.1.0`, not yet published). The solvers use floating-point arithmetic. Exact or rational arithmetic is planned only for audit-sensitive flux calculations and is not yet implemented. See [CHANGELOG.md](CHANGELOG.md).

## Overview

Simulacrum builds mathematically explicit models of physiology and fits them to data. It covers:

- **Solvers:** explicit Euler and classical Runge-Kutta 4 for user-defined ODE systems, and a 1D diffusion solver for PDEs.
- **PK/PD models:** oral one-compartment pharmacokinetics, and an insulin-glucose pharmacodynamic model.
- **Cross-talk:** a graph of organ or tissue nodes coupled by edges, so one node's state can influence another's. The `build_adipose_igf1_breast` helper builds the example system from the system design: adipose insulin sensitivity affecting circulating IGF-1 and breast tissue proliferation.
- **Calibration:** fits parameters to target observations by minimizing the sum of squared errors.

## Modules

| Module | Purpose |
|--------|---------|
| `solver` | `OdeSystem` trait, `euler_step`, `rk4_step`, `integrate`, and `solve_1d_diffusion`. |
| `pkpd` | `OralOneCompartment` and `InsulinGlucose` models. |
| `crosstalk` | `CrossTalkSystem`, `OsNode`, and `OsEdge`, and `build_adipose_igf1_breast`. |
| `calibration` | `ParametricOde`, `simulate_parametric`, `sse`, and `calibrate`. |
| `storage` | Writes simulation runs, parameter sets, calibration targets, and outputs to the database, and mirrors outputs into Chronos and Plexus. |

## Usage

Integrate an oral one-compartment PK model:

```rust
use tpt_soma_simulacrum::pkpd::OralOneCompartment;

fn main() -> Result<(), tpt_soma_simulacrum::SimulacrumError> {
    // ka = absorption rate, ke = elimination rate, v = volume of distribution
    let model = OralOneCompartment::new(1.2, 0.15, 40.0)?;
    let curve = model.simulate(500.0, 0.0, 0.05, 480);
    let (t_end, c_end) = curve.last().copied().unwrap_or((0.0, 0.0));
    println!("t = {t_end:.1} h, concentration = {c_end:.3}");
    Ok(())
}
```

Writing a custom system means implementing `OdeSystem` and calling `integrate` with a step function such as `rk4_step`.

## Calibration

`calibrate` takes a `ParametricOde` system, initial state and time step, observed series, and initial parameter guesses, and fits the parameters by gradient descent so the simulated series matches the observations. The `sse` function measures the mismatch being minimized, and `simulate_parametric` is the forward model the fit compares against.

Gradient descent finds a local minimum, so start values matter. Check the fitted parameters against the data before using them.

## Persistence and mirroring

- `insert_simulation_run`, `insert_parameter_set`, `insert_calibration_target`, and `insert_simulation_output` record each run.
- `get_simulation_outputs` reads them back.
- `mirror_outputs_to_chronos` copies outputs into the time-series store, so simulated trajectories can be queried alongside observed ones.
- `mirror_run_to_plexus` mirrors a run into the Plexus graph store.

## Testing

```bash
cargo test -p tpt-soma-simulacrum
```

- `tests/systemic_e2e.rs` runs the cross-talk system end to end.
- Unit tests cover solver convergence and the PK/PD models.

## Dependencies on other crates

`tpt-soma-core`, `tpt-soma-capability`, and `tpt-soma-audit`.

## License

Licensed under either of [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE) at your option.
