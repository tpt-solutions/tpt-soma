//! Autoimmune disease-activity models (Phase 4, `tpt-soma-pathos`).
//!
//! Implements the published DAS28-CRP disease-activity score for rheumatoid
//! arthritis (Fransen & van der Heijde, 2005). This is a standard, reproducible
//! formula, not an original model. Research use only.

use crate::{PathosError, Result};

/// DAS28-CRP disease-activity category.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Das28Category {
    Remission,
    Low,
    Moderate,
    High,
}

/// DAS28-CRP score from 28-joint counts, CRP (mg/L) and patient global health
/// (0-100 visual analogue scale).
///
/// `DAS28-CRP = 0.56*sqrt(TJC28) + 0.28*sqrt(SJC28) + 0.36*ln(CRP + 1) + 0.014*GH + 0.96`
pub fn das28_crp(tjc28: u8, sjc28: u8, crp_mg_l: f64, global_health: f64) -> Result<f64> {
    if tjc28 > 28 || sjc28 > 28 {
        return Err(PathosError::InvalidInput(
            "joint counts must be in [0, 28]".to_string(),
        ));
    }
    if crp_mg_l < 0.0 {
        return Err(PathosError::InvalidInput(
            "CRP must be non-negative".to_string(),
        ));
    }
    if !(0.0..=100.0).contains(&global_health) {
        return Err(PathosError::InvalidInput(
            "global health must be in [0, 100]".to_string(),
        ));
    }
    Ok(0.56 * (tjc28 as f64).sqrt()
        + 0.28 * (sjc28 as f64).sqrt()
        + 0.36 * (crp_mg_l + 1.0).ln()
        + 0.014 * global_health
        + 0.96)
}

/// Map a DAS28-CRP score to its standard activity category
/// (remission < 2.6, low <= 3.2, moderate <= 5.1, high > 5.1).
pub fn das28_category(score: f64) -> Das28Category {
    if score < 2.6 {
        Das28Category::Remission
    } else if score <= 3.2 {
        Das28Category::Low
    } else if score <= 5.1 {
        Das28Category::Moderate
    } else {
        Das28Category::High
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_das28_crp_known_value() {
        // 0.56*sqrt(4) + 0.28*sqrt(2) + 0.36*ln(11) + 0.014*50 + 0.96
        let expected = 0.56 * 2.0 + 0.28 * 2f64.sqrt() + 0.36 * 11f64.ln() + 0.7 + 0.96;
        let s = das28_crp(4, 2, 10.0, 50.0).unwrap();
        assert!((s - expected).abs() < 1e-12);
    }

    #[test]
    fn test_das28_categories() {
        assert_eq!(das28_category(2.0), Das28Category::Remission);
        assert_eq!(das28_category(3.0), Das28Category::Low);
        assert_eq!(das28_category(4.5), Das28Category::Moderate);
        assert_eq!(das28_category(5.5), Das28Category::High);
    }

    #[test]
    fn test_das28_rejects_invalid() {
        assert!(das28_crp(29, 0, 1.0, 50.0).is_err());
        assert!(das28_crp(0, 0, -1.0, 50.0).is_err());
        assert!(das28_crp(0, 0, 1.0, 101.0).is_err());
    }
}
