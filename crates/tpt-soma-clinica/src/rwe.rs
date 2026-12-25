//! Real-world evidence (RWE) analytics on observational datasets (Phase 4,
//! `tpt-soma-clinica`).
//!
//! Standard, auditable estimators: Kaplan–Meier survival with median survival,
//! two-group log-rank test, and crude incidence rates with an approximate
//! Poisson confidence interval. Inputs are `(time, event)` pairs where
//! `event == true` marks an observed event and `false` a censored observation.

use crate::stats::{chi2_1df_sf, normal_quantile};
use crate::{ClinicaError, Result};

/// One step of a Kaplan–Meier curve at a distinct event time.
#[derive(Debug, Clone, PartialEq)]
pub struct KmPoint {
    pub time: f64,
    pub at_risk: usize,
    pub events: usize,
    pub survival: f64,
}

/// Kaplan–Meier estimate. Returns one point per distinct event time.
pub fn kaplan_meier(obs: &[(f64, bool)]) -> Result<Vec<KmPoint>> {
    validate_times(obs)?;
    let mut sorted: Vec<(f64, bool)> = obs.to_vec();
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0));

    let mut out = Vec::new();
    let mut survival = 1.0;
    let mut i = 0;
    let n_total = sorted.len();
    while i < n_total {
        let t = sorted[i].0;
        let at_risk = n_total - i;
        let mut d = 0usize;
        let mut j = i;
        while j < n_total && sorted[j].0 == t {
            if sorted[j].1 {
                d += 1;
            }
            j += 1;
        }
        if d > 0 {
            survival *= 1.0 - d as f64 / at_risk as f64;
            out.push(KmPoint {
                time: t,
                at_risk,
                events: d,
                survival,
            });
        }
        i = j;
    }
    Ok(out)
}

/// Median survival: first time the KM curve drops to 0.5 or below, if reached.
pub fn median_survival(curve: &[KmPoint]) -> Option<f64> {
    curve.iter().find(|p| p.survival <= 0.5).map(|p| p.time)
}

/// Two-group log-rank test. Returns `(chi_square, p_value)` with 1 df.
pub fn log_rank_test(a: &[(f64, bool)], b: &[(f64, bool)]) -> Result<(f64, f64)> {
    validate_times(a)?;
    validate_times(b)?;
    if a.is_empty() || b.is_empty() {
        return Err(ClinicaError::Stats(
            "both groups must be non-empty".to_string(),
        ));
    }
    let mut times: Vec<f64> = a
        .iter()
        .chain(b.iter())
        .filter(|o| o.1)
        .map(|o| o.0)
        .collect();
    times.sort_by(|x, y| x.total_cmp(y));
    times.dedup();

    let mut observed_a = 0.0;
    let mut expected_a = 0.0;
    let mut variance = 0.0;
    for t in times {
        let n_a = a.iter().filter(|o| o.0 >= t).count() as f64;
        let n_b = b.iter().filter(|o| o.0 >= t).count() as f64;
        let d_a = a.iter().filter(|o| o.0 == t && o.1).count() as f64;
        let d_b = b.iter().filter(|o| o.0 == t && o.1).count() as f64;
        let n = n_a + n_b;
        let d = d_a + d_b;
        if n < 2.0 {
            continue;
        }
        observed_a += d_a;
        expected_a += d * n_a / n;
        variance += d * (n_a / n) * (n_b / n) * (n - d) / (n - 1.0);
    }
    if variance <= 0.0 {
        return Err(ClinicaError::Stats(
            "no variance: no informative events".to_string(),
        ));
    }
    let chi2 = (observed_a - expected_a).powi(2) / variance;
    Ok((chi2, chi2_1df_sf(chi2)))
}

/// Crude incidence rate per person-time with an approximate 95% CI
/// (normal approximation on the count, `events ± z * sqrt(events)`).
/// Returns `(rate, lower, upper)`.
pub fn incidence_rate(events: u64, person_time: f64) -> Result<(f64, f64, f64)> {
    if person_time <= 0.0 || !person_time.is_finite() {
        return Err(ClinicaError::InvalidInput(
            "person-time must be positive".to_string(),
        ));
    }
    let z = normal_quantile(0.975)?;
    let e = events as f64;
    let rate = e / person_time;
    let lower = ((e - z * e.sqrt()).max(0.0)) / person_time;
    let upper = (e + z * e.sqrt()) / person_time;
    Ok((rate, lower, upper))
}

fn validate_times(obs: &[(f64, bool)]) -> Result<()> {
    if obs.iter().any(|(t, _)| !t.is_finite() || *t < 0.0) {
        return Err(ClinicaError::InvalidInput(
            "follow-up times must be finite and non-negative".to_string(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_km_no_censoring_matches_empirical() {
        // 4 subjects, events at 1,2,3,4 -> S = 0.75, 0.5, 0.25, 0.0
        let obs = [(1.0, true), (2.0, true), (3.0, true), (4.0, true)];
        let c = kaplan_meier(&obs).unwrap();
        assert_eq!(c.len(), 4);
        assert!((c[0].survival - 0.75).abs() < 1e-12);
        assert!((c[1].survival - 0.5).abs() < 1e-12);
        assert_eq!(median_survival(&c), Some(2.0));
    }

    #[test]
    fn test_km_censoring_reduces_risk_set() {
        // censored at 2 removes subject from risk set before event at 3.
        let obs = [(1.0, true), (2.0, false), (3.0, true)];
        let c = kaplan_meier(&obs).unwrap();
        assert_eq!(c[1].at_risk, 1);
        assert!(c[1].survival.abs() < 1e-12);
    }

    #[test]
    fn test_log_rank_detects_separation() {
        let fast: Vec<(f64, bool)> = (1..=10).map(|i| (i as f64, true)).collect();
        let slow: Vec<(f64, bool)> = (11..=20).map(|i| (i as f64, true)).collect();
        let (chi2, p) = log_rank_test(&fast, &slow).unwrap();
        assert!(chi2 > 10.0);
        assert!(p < 0.01, "p = {p}");
    }

    #[test]
    fn test_log_rank_identical_groups_not_significant() {
        let g: Vec<(f64, bool)> = (1..=10).map(|i| (i as f64, true)).collect();
        let (chi2, p) = log_rank_test(&g, &g).unwrap();
        assert!(chi2 < 1e-9);
        assert!(p > 0.9);
    }

    #[test]
    fn test_incidence_rate() {
        let (rate, lo, hi) = incidence_rate(10, 100.0).unwrap();
        assert!((rate - 0.1).abs() < 1e-12);
        assert!(lo < rate && rate < hi);
        assert!(incidence_rate(1, 0.0).is_err());
    }
}
