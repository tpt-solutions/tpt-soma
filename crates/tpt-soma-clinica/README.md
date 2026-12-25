# tpt-soma-clinica

Clinical research tooling for `tpt-soma`: trial design and eligibility, adverse-event handling, cohort discovery, biomarker association, real-world-evidence survival analysis, and a small statistics toolkit.

Part of the [`tpt-soma`](https://github.com/tpt-soma/tpt-soma) multi-scale computational physiology platform.

## Status

Pre-release (`0.1.0`, not yet published). This is an initial slice of the Phase 4 clinical scope, with the statistics and rules tested in isolation. See [CHANGELOG.md](CHANGELOG.md).

## Overview

Clinica is where `tpt-soma` supports clinical study work: deciding who is eligible for a trial, tracking enrollment, reporting adverse events on time, finding biomarkers that separate cases from controls, and estimating survival from observational data.

The statistics are implemented directly, without an external numerics dependency, so each function's behavior is visible and tested.

## Modules

| Module | Purpose |
|--------|---------|
| `stats` | Descriptive statistics, Welch's t-test, Pearson correlation, the normal CDF and quantile, and the chi-squared survival function. |
| `biomarker` | Point-biserial correlation and biomarker association for case/control data. |
| `cohort` | Cohort discovery: `BiomarkerCohortFilter` builds a parameterized SQL query over clinical observations, and `discover_cohort` runs it. |
| `trial` | Eligibility criteria and evaluation, recruitment funnels, arm validation, two-group sample-size estimation, and adverse-event validation and summaries. |
| `rwe` | Real-world evidence: Kaplan-Meier survival curves, median survival, the log-rank test, and incidence rates with confidence intervals. |
| `storage` | Writes trial cohorts, biomarker results, and adverse events to the Keystone database. |

## Features

### Trial design and eligibility

- `EligibilityCriteria` combines `Rule` clauses over `Param` values from a `SubjectProfile`.
- `evaluate_eligibility` returns an `EligibilityResult` for one subject.
- `recruitment_funnel` summarizes screened, eligible, and enrolled counts as a `RecruitmentFunnel`, with eligibility and enrollment rates.
- `sample_size_two_means` estimates the per-arm sample size for comparing two means.
- `validate_arms` checks trial arm definitions.

### Adverse events

- `AdverseEvent` records are checked by `validate_adverse_event`.
- `is_sae_report_timely` tests whether a serious adverse event was reported within its window.
- `summarize_adverse_events` produces `ArmAeSummary` counts per arm, using `AeOutcome`.

### Biomarkers and cohorts

- `associate_biomarker` tests a biomarker against a case/control split and returns a `BiomarkerResult`.
- `build_cohort_query` returns the SQL text and bound parameters for a `BiomarkerCohortFilter`. Values are bound, never interpolated.

### Survival and incidence

- `kaplan_meier` produces `KmPoint` values from `(time, event)` observations.
- `log_rank_test` compares two groups and returns the statistic and p-value.
- `incidence_rate` returns the rate per unit of person-time with its interval.

## Usage

```rust
use tpt_soma_clinica::rwe::{kaplan_meier, log_rank_test, median_survival};

fn survival(arm_a: &[(f64, bool)], arm_b: &[(f64, bool)]) -> Result<(), Box<dyn std::error::Error>> {
    let curve = kaplan_meier(arm_a)?;
    println!("median survival: {:?}", median_survival(&curve));
    let (statistic, p_value) = log_rank_test(arm_a, arm_b)?;
    println!("log-rank: {statistic:.3}, p = {p_value:.4}");
    Ok(())
}
```

## Data classes and storage

Migration `20240101000009_clinica_adverse_events.sql` in `tpt-soma-core` creates the adverse-event table. Biomarker results are recorded to the `biomarker_discovery` table.

## Testing

```bash
cargo test -p tpt-soma-clinica
```

Tests cover the statistical functions, eligibility evaluation, adverse-event timeliness and validation, and the cohort query builder.

## Dependencies on other crates

`tpt-soma-core` for database access.

## License

Licensed under either of [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE) at your option.
