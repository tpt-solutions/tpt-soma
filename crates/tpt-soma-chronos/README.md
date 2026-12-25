# tpt-soma-chronos

The time-series and longitudinal data engine for `tpt-soma`: continuous glucose monitor (CGM) ingestion, resampling and gap-filling, glycemic variability, organ-function trajectories, and circadian rhythm analysis.

Part of the [`tpt-soma`](https://github.com/tpt-soma/tpt-soma) multi-scale computational physiology platform.

## Status

Pre-release (`0.1.0`, not yet published). See [CHANGELOG.md](CHANGELOG.md).

## Overview

The time scale of the platform: how the body changes from minutes to decades. Chronos handles two kinds of data:

- **Continuous sensor data**, mainly CGM readings from Dexcom and FreeStyle Libre devices.
- **Longitudinal trajectories** of clinical measures such as eGFR, LFTs, and blood panel results, where the rate of change matters as much as any single value.

## Features

### CGM ingestion

- Parsers for Dexcom and Libre data, both as CSV export (`parse_dexcom_csv`, `parse_libre_csv`) and as binary stream (`parse_dexcom_stream`, `parse_libre_stream`).
- `CgmSource` identifies the device family: Dexcom G6 and G7, Libre 1, 2, and 3, or a custom source.
- `validate_cgm_readings` and `sort_readings` check and order readings before analysis.

### Resampling and gap-filling

- `resample_time_series` converts irregular readings onto a regular grid, with a configurable `ResampleConfig` and `InterpolationMethod`.
- `fill_gaps` fills missing intervals using a `GapFillMethod`.
- `rolling_statistics` computes windowed statistics (`RollingStat`) over a series.

### Glycemic variability

- `calculate_glycemic_variability` computes variability metrics from CGM readings.
- Time-in-range, time-above-range, and time-below-range metrics are provided as `TimeInRangeMetrics`, `TimeAboveRangeMetrics`, and `TimeBelowRangeMetrics`.

### Trajectories

- `OrganFunctionTrajectory` holds a series of `TrajectoryPoint` values for one measure.
- `analyze_trajectory` reports rate of change and related statistics.
- `compare_trajectories` compares two trajectories.
- `Anomaly` and `AnomalySeverity` flag outlying points.

### Rhythms

- `analyze_rhythms` looks for circadian and ultradian structure in a timestamped series and returns a `RhythmAnalysis`.

### Storage

- `insert_cgm_reading` and `insert_cgm_readings` write to the Keystone Postgres database.

## Usage

```rust
use tpt_soma_chronos::cgm::{parse_dexcom_csv, sort_readings, validate_cgm_readings};

fn load(csv: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut readings = parse_dexcom_csv(csv)?;
    sort_readings(&mut readings);
    validate_cgm_readings(&readings)?;
    Ok(())
}
```

## Data classes

The crate defines two data-class identifiers that are checked by the capability system:

- `DATA_CLASS_CGM_CONTINUOUS`
- `DATA_CLASS_ORGAN_FUNCTION_TRAJECTORY`

## Testing

```bash
cargo test -p tpt-soma-chronos
```

`tests/golden_file_tests.rs` checks parser and analysis output against stored reference files.

## Dependencies on other crates

`tpt-soma-core` (database pool and data access), `tpt-soma-capability` (data-class checks), `tpt-soma-audit`, and `tpt-soma-harmonize`.

## License

Licensed under either of [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE) at your option.
