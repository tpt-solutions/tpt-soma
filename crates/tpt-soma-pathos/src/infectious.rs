//! Infectious-disease transmission models (Phase 4, `tpt-soma-pathos`).
//!
//! Standard SIR-model relations: reproduction number from exponential growth
//! rate, herd-immunity threshold, and the final-size equation solved by fixed
//! point iteration. Textbook results, provided for transparent research use.

use crate::{PathosError, Result};

/// Basic reproduction number for an SIR model from the early exponential growth
/// rate `r` (per day) and mean infectious period `1/gamma` (days):
/// `R0 = 1 + r / gamma`.
pub fn r0_from_growth_rate(growth_rate: f64, mean_infectious_days: f64) -> Result<f64> {
    if mean_infectious_days <= 0.0 {
        return Err(PathosError::InvalidInput(
            "mean infectious period must be positive".to_string(),
        ));
    }
    let r0 = 1.0 + growth_rate * mean_infectious_days;
    if r0 <= 0.0 {
        return Err(PathosError::InvalidInput(
            "growth rate implies non-positive R0".to_string(),
        ));
    }
    Ok(r0)
}

/// Herd-immunity threshold `1 - 1/R0` (fraction that must be immune). Zero when
/// `R0 <= 1`.
pub fn herd_immunity_threshold(r0: f64) -> Result<f64> {
    if r0 <= 0.0 {
        return Err(PathosError::InvalidInput("R0 must be positive".to_string()));
    }
    Ok((1.0 - 1.0 / r0).max(0.0))
}

/// Final epidemic size `z` (fraction ever infected) of an SIR epidemic with no
/// prior immunity, from the final-size equation `z = 1 - exp(-R0 * z)`.
pub fn final_epidemic_size(r0: f64) -> Result<f64> {
    if r0 <= 0.0 {
        return Err(PathosError::InvalidInput("R0 must be positive".to_string()));
    }
    if r0 <= 1.0 {
        return Ok(0.0);
    }
    // Fixed-point iteration converges for R0 > 1 starting from z = 1.
    let mut z = 0.5_f64;
    for _ in 0..10_000 {
        let next = 1.0 - (-r0 * z).exp();
        if (next - z).abs() < 1e-13 {
            return Ok(next);
        }
        z = next;
    }
    Ok(z)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_r0_from_growth_rate() {
        // r = 0.2/day, 5-day infectious period -> R0 = 2.0
        let r0 = r0_from_growth_rate(0.2, 5.0).unwrap();
        assert!((r0 - 2.0).abs() < 1e-12);
        assert!(r0_from_growth_rate(0.2, 0.0).is_err());
    }

    #[test]
    fn test_herd_immunity_threshold() {
        assert!((herd_immunity_threshold(2.0).unwrap() - 0.5).abs() < 1e-12);
        assert_eq!(herd_immunity_threshold(0.8).unwrap(), 0.0);
    }

    #[test]
    fn test_final_size_satisfies_equation() {
        let r0 = 2.5;
        let z = final_epidemic_size(r0).unwrap();
        assert!((z - (1.0 - (-r0 * z).exp())).abs() < 1e-10);
        // Known reference: R0 = 2 gives z ~= 0.7968.
        let z2 = final_epidemic_size(2.0).unwrap();
        assert!((z2 - 0.7968).abs() < 1e-4);
        assert_eq!(final_epidemic_size(0.9).unwrap(), 0.0);
    }
}
