# Changelog

All notable changes to `tpt-soma-clinica` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this crate uses [Semantic Versioning](https://semver.org/). Until 1.0.0, minor versions may include breaking changes.

## [Unreleased]

### Added

- `stats` module: mean, sample variance, Welch's t-test, Pearson correlation, normal CDF and quantile, and the chi-squared (1 df) survival function.
- `biomarker` module: point-biserial correlation and `associate_biomarker`, returning a `BiomarkerResult`.
- `cohort` module: `BiomarkerCohortFilter` and `build_cohort_query`, which builds a parameterized query, and `discover_cohort` to run it.
- `trial` module: `EligibilityCriteria` and `evaluate_eligibility`, `RecruitmentFunnel` with eligibility and enrollment rates, `validate_arms`, and `sample_size_two_means`.
- Adverse-event handling: `AdverseEvent` validation, serious-adverse-event reporting timeliness (`is_sae_report_timely`), and per-arm summaries (`summarize_adverse_events`).
- `rwe` module: Kaplan-Meier estimation, median survival, the log-rank test, and incidence rates with intervals.
- `storage` module: writes trial cohorts, biomarker results, and adverse events to the database.
- Error type `ClinicaError` and `Result` alias at the crate root.

### Known limitations

- The statistical functions are implemented in-house and covered by unit tests. They have not yet been cross-checked against an external statistics package.
- Trial design covers two-group sample size only. Multi-arm and adaptive designs are not yet implemented.
