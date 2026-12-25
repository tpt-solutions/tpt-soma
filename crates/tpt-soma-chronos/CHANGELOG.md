# Changelog

All notable changes to `tpt-soma-chronos` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this crate uses [Semantic Versioning](https://semver.org/). Until 1.0.0, minor versions may include breaking changes.

## [Unreleased]

### Added

- CGM parsers for Dexcom (CSV and stream) and FreeStyle Libre (CSV and stream), with `CgmSource` identifying the device family.
- `validate_cgm_readings` and `sort_readings`.
- `resample_time_series` with configurable `ResampleConfig` and `InterpolationMethod`.
- `fill_gaps` with `GapFillMethod`, and `rolling_statistics` with `RollingStat`.
- `calculate_glycemic_variability` with time-in-range, time-above-range, and time-below-range metrics.
- `OrganFunctionTrajectory` with `analyze_trajectory` and `compare_trajectories`, including `Anomaly` detection with `AnomalySeverity`.
- `analyze_rhythms` for circadian and ultradian structure, returning `RhythmAnalysis`.
- Storage helpers `insert_cgm_reading` and `insert_cgm_readings`.
- Golden-file tests for parser and analysis output.

### Known limitations

- Trajectory analysis reports rates of change and comparisons. Disease-progression prediction is not yet implemented.
