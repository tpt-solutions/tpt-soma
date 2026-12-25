//! Clinical trial design & management (Phase 4, `tpt-soma-clinica`).
//!
//! Pure, storage-independent logic for: structured eligibility evaluation
//! (inclusion/exclusion criteria), recruitment funnel accounting, two-arm
//! protocol design (sample size), and adverse-event tracking with CTCAE-style
//! grading and summaries per arm.

use crate::stats::normal_quantile;
use crate::{ClinicaError, Result};
use std::collections::HashMap;

// ---------------------------------------------------------------------------
// Eligibility
// ---------------------------------------------------------------------------

/// De-identified subject attributes used for eligibility checks.
#[derive(Debug, Clone, Default)]
pub struct SubjectProfile {
    pub subject_id: String,
    pub age: Option<f64>,
    pub sex: Option<String>,
    /// Latest numeric observation per LOINC code.
    pub observations: HashMap<String, f64>,
    /// Condition codes (e.g. SNOMED CT) present on the subject.
    pub conditions: Vec<String>,
}

/// A single eligibility rule.
#[derive(Debug, Clone, PartialEq)]
pub enum Rule {
    AgeBetween {
        min: f64,
        max: f64,
    },
    SexIs(String),
    ObservationBetween {
        loinc_code: String,
        min: f64,
        max: f64,
    },
    HasCondition(String),
}

impl Rule {
    /// Whether the subject satisfies this rule. A missing attribute never
    /// satisfies a rule (conservative: unknown is not eligible).
    pub fn matches(&self, s: &SubjectProfile) -> bool {
        match self {
            Rule::AgeBetween { min, max } => s.age.is_some_and(|a| a >= *min && a <= *max),
            Rule::SexIs(sex) => s
                .sex
                .as_deref()
                .is_some_and(|x| x.eq_ignore_ascii_case(sex)),
            Rule::ObservationBetween {
                loinc_code,
                min,
                max,
            } => s
                .observations
                .get(loinc_code)
                .is_some_and(|v| *v >= *min && *v <= *max),
            Rule::HasCondition(code) => s.conditions.iter().any(|c| c == code),
        }
    }
}

/// Protocol eligibility criteria.
#[derive(Debug, Clone, Default)]
pub struct EligibilityCriteria {
    /// All inclusion rules must hold.
    pub inclusion: Vec<Rule>,
    /// No exclusion rule may hold.
    pub exclusion: Vec<Rule>,
}

/// Result of evaluating a subject against protocol criteria.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EligibilityResult {
    pub subject_id: String,
    pub eligible: bool,
    /// Indices into `inclusion` that the subject failed.
    pub failed_inclusion: Vec<usize>,
    /// Indices into `exclusion` that the subject triggered.
    pub triggered_exclusion: Vec<usize>,
}

/// Evaluate one subject against the criteria.
pub fn evaluate_eligibility(s: &SubjectProfile, c: &EligibilityCriteria) -> EligibilityResult {
    let failed_inclusion: Vec<usize> = c
        .inclusion
        .iter()
        .enumerate()
        .filter(|(_, r)| !r.matches(s))
        .map(|(i, _)| i)
        .collect();
    let triggered_exclusion: Vec<usize> = c
        .exclusion
        .iter()
        .enumerate()
        .filter(|(_, r)| r.matches(s))
        .map(|(i, _)| i)
        .collect();
    EligibilityResult {
        subject_id: s.subject_id.clone(),
        eligible: failed_inclusion.is_empty() && triggered_exclusion.is_empty(),
        failed_inclusion,
        triggered_exclusion,
    }
}

// ---------------------------------------------------------------------------
// Recruitment funnel
// ---------------------------------------------------------------------------

/// Recruitment funnel counts with stage conversion rates.
#[derive(Debug, Clone, PartialEq)]
pub struct RecruitmentFunnel {
    pub screened: usize,
    pub eligible: usize,
    pub enrolled: usize,
}

impl RecruitmentFunnel {
    /// Fraction of screened subjects who are eligible (0 if none screened).
    pub fn eligibility_rate(&self) -> f64 {
        ratio(self.eligible, self.screened)
    }

    /// Fraction of eligible subjects who enrolled (0 if none eligible).
    pub fn enrollment_rate(&self) -> f64 {
        ratio(self.enrolled, self.eligible)
    }
}

fn ratio(num: usize, den: usize) -> f64 {
    if den == 0 {
        0.0
    } else {
        num as f64 / den as f64
    }
}

/// Build a funnel from eligibility results and the number of subjects enrolled.
/// `enrolled` is capped at the eligible count.
pub fn recruitment_funnel(results: &[EligibilityResult], enrolled: usize) -> RecruitmentFunnel {
    let eligible = results.iter().filter(|r| r.eligible).count();
    RecruitmentFunnel {
        screened: results.len(),
        eligible,
        enrolled: enrolled.min(eligible),
    }
}

// ---------------------------------------------------------------------------
// Protocol design
// ---------------------------------------------------------------------------

/// A treatment arm with its allocation ratio relative to other arms.
#[derive(Debug, Clone, PartialEq)]
pub struct Arm {
    pub name: String,
    pub allocation_ratio: f64,
}

/// Validate that a protocol has at least two arms with positive, unique names
/// and positive allocation ratios.
pub fn validate_arms(arms: &[Arm]) -> Result<()> {
    if arms.len() < 2 {
        return Err(ClinicaError::InvalidInput(
            "a protocol needs at least two arms".to_string(),
        ));
    }
    let mut names = std::collections::HashSet::new();
    for a in arms {
        if a.name.trim().is_empty() {
            return Err(ClinicaError::InvalidInput("arm name is empty".to_string()));
        }
        if !names.insert(a.name.as_str()) {
            return Err(ClinicaError::InvalidInput(format!(
                "duplicate arm '{}'",
                a.name
            )));
        }
        if a.allocation_ratio.is_nan()
            || a.allocation_ratio <= 0.0
            || !a.allocation_ratio.is_finite()
        {
            return Err(ClinicaError::InvalidInput(format!(
                "arm '{}' needs a positive allocation ratio",
                a.name
            )));
        }
    }
    Ok(())
}

/// Per-arm sample size for a two-arm comparison of means (normal approximation):
/// `n1 = (z_{1-alpha/2} + z_{power})^2 * sd^2 * (1 + 1/k) / delta^2`, with
/// `k = n2/n1` the allocation ratio. Returns `(n_control, n_treatment)` after
/// inflating each by `dropout_rate` and rounding up.
pub fn sample_size_two_means(
    delta: f64,
    sd: f64,
    alpha: f64,
    power: f64,
    allocation_ratio: f64,
    dropout_rate: f64,
) -> Result<(usize, usize)> {
    if delta == 0.0 || sd <= 0.0 || allocation_ratio <= 0.0 {
        return Err(ClinicaError::InvalidInput(
            "delta must be non-zero; sd and allocation ratio must be positive".to_string(),
        ));
    }
    if !(0.0..1.0).contains(&dropout_rate) {
        return Err(ClinicaError::InvalidInput(
            "dropout rate must be in [0, 1)".to_string(),
        ));
    }
    let z_alpha = normal_quantile(1.0 - alpha / 2.0)?;
    let z_power = normal_quantile(power)?;
    let n1 =
        (z_alpha + z_power).powi(2) * sd * sd * (1.0 + 1.0 / allocation_ratio) / (delta * delta);
    let n2 = n1 * allocation_ratio;
    let inflate = |n: f64| (n / (1.0 - dropout_rate)).ceil() as usize;
    Ok((inflate(n1), inflate(n2)))
}

// ---------------------------------------------------------------------------
// Adverse events
// ---------------------------------------------------------------------------

/// Outcome of an adverse event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AeOutcome {
    Recovered,
    Recovering,
    Ongoing,
    Fatal,
    Unknown,
}

/// An adverse event observed for a trial participant.
#[derive(Debug, Clone, PartialEq)]
pub struct AdverseEvent {
    pub subject_id: String,
    pub arm: String,
    /// MedDRA-style preferred term.
    pub term: String,
    /// CTCAE severity grade, 1 (mild) to 5 (death).
    pub grade: u8,
    /// Serious adverse event (death, hospitalization, life-threatening, etc.).
    pub serious: bool,
    /// Day of study on which the event began.
    pub onset_day: u32,
    pub outcome: AeOutcome,
}

/// Validate a single adverse-event record.
pub fn validate_adverse_event(ae: &AdverseEvent) -> Result<()> {
    if !(1..=5).contains(&ae.grade) {
        return Err(ClinicaError::InvalidInput(
            "CTCAE grade must be 1-5".to_string(),
        ));
    }
    if ae.term.trim().is_empty() {
        return Err(ClinicaError::InvalidInput(
            "adverse event term is empty".to_string(),
        ));
    }
    if ae.grade == 5 && ae.outcome != AeOutcome::Fatal {
        return Err(ClinicaError::InvalidInput(
            "grade 5 events must have a fatal outcome".to_string(),
        ));
    }
    Ok(())
}

/// Whether an SAE report was submitted within the required window.
pub fn is_sae_report_timely(hours_from_awareness: f64, window_hours: f64) -> bool {
    hours_from_awareness >= 0.0 && hours_from_awareness <= window_hours
}

/// Per-arm adverse-event summary.
#[derive(Debug, Clone, PartialEq)]
pub struct ArmAeSummary {
    pub arm: String,
    pub participants: usize,
    pub events: usize,
    pub serious_events: usize,
    pub subjects_with_ae: usize,
    /// Subjects with at least one AE per 100 participants.
    pub incidence_per_100: f64,
    pub grade_5_events: usize,
}

/// Summarize adverse events by arm. `arm_sizes` gives the number of enrolled
/// participants per arm. Arms with events but no declared size are an error.
pub fn summarize_adverse_events(
    events: &[AdverseEvent],
    arm_sizes: &HashMap<String, usize>,
) -> Result<Vec<ArmAeSummary>> {
    for e in events {
        validate_adverse_event(e)?;
        if !arm_sizes.contains_key(&e.arm) {
            return Err(ClinicaError::InvalidInput(format!(
                "no participant count for arm '{}'",
                e.arm
            )));
        }
    }
    let mut names: Vec<&String> = arm_sizes.keys().collect();
    names.sort();
    let mut out = Vec::with_capacity(names.len());
    for name in names {
        let participants = arm_sizes[name];
        let arm_events: Vec<&AdverseEvent> = events.iter().filter(|e| &e.arm == name).collect();
        let subjects: std::collections::HashSet<&str> =
            arm_events.iter().map(|e| e.subject_id.as_str()).collect();
        let subjects_with_ae = subjects.len();
        out.push(ArmAeSummary {
            arm: name.clone(),
            participants,
            events: arm_events.len(),
            serious_events: arm_events.iter().filter(|e| e.serious).count(),
            subjects_with_ae,
            incidence_per_100: if participants == 0 {
                0.0
            } else {
                100.0 * subjects_with_ae as f64 / participants as f64
            },
            grade_5_events: arm_events.iter().filter(|e| e.grade == 5).count(),
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(id: &str, age: f64, sex: &str) -> SubjectProfile {
        SubjectProfile {
            subject_id: id.to_string(),
            age: Some(age),
            sex: Some(sex.to_string()),
            ..Default::default()
        }
    }

    fn criteria() -> EligibilityCriteria {
        EligibilityCriteria {
            inclusion: vec![
                Rule::AgeBetween {
                    min: 18.0,
                    max: 65.0,
                },
                Rule::ObservationBetween {
                    loinc_code: "4548-4".to_string(),
                    min: 6.5,
                    max: 10.0,
                },
            ],
            exclusion: vec![Rule::HasCondition("44054006".to_string())],
        }
    }

    #[test]
    fn test_eligible_subject_passes() {
        let mut s = profile("s1", 40.0, "F");
        s.observations.insert("4548-4".to_string(), 7.2);
        let r = evaluate_eligibility(&s, &criteria());
        assert!(r.eligible);
        assert!(r.failed_inclusion.is_empty());
    }

    #[test]
    fn test_missing_observation_is_not_eligible() {
        let s = profile("s2", 40.0, "M");
        let r = evaluate_eligibility(&s, &criteria());
        assert!(!r.eligible);
        assert_eq!(r.failed_inclusion, vec![1]);
    }

    #[test]
    fn test_exclusion_condition_blocks_enrollment() {
        let mut s = profile("s3", 50.0, "F");
        s.observations.insert("4548-4".to_string(), 8.0);
        s.conditions.push("44054006".to_string());
        let r = evaluate_eligibility(&s, &criteria());
        assert!(!r.eligible);
        assert_eq!(r.triggered_exclusion, vec![0]);
    }

    #[test]
    fn test_funnel_rates() {
        let mut ok = profile("a", 30.0, "F");
        ok.observations.insert("4548-4".to_string(), 7.0);
        let results = vec![
            evaluate_eligibility(&ok, &criteria()),
            evaluate_eligibility(&profile("b", 90.0, "M"), &criteria()),
        ];
        let f = recruitment_funnel(&results, 5);
        assert_eq!(f.screened, 2);
        assert_eq!(f.eligible, 1);
        assert_eq!(f.enrolled, 1); // capped at eligible
        assert!((f.eligibility_rate() - 0.5).abs() < 1e-12);
        assert!((f.enrollment_rate() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn test_validate_arms() {
        let ok = vec![
            Arm {
                name: "control".into(),
                allocation_ratio: 1.0,
            },
            Arm {
                name: "drug".into(),
                allocation_ratio: 1.0,
            },
        ];
        assert!(validate_arms(&ok).is_ok());
        assert!(validate_arms(&ok[..1]).is_err());
        let dup = vec![ok[0].clone(), ok[0].clone()];
        assert!(validate_arms(&dup).is_err());
    }

    #[test]
    fn test_sample_size_matches_reference() {
        // Classic: delta = 0.5 SD, alpha 0.05 two-sided, power 0.8, 1:1 -> 2*(1.96+0.84)^2/0.25 = 62.8 -> 63 per arm.
        let (n1, n2) = sample_size_two_means(0.5, 1.0, 0.05, 0.8, 1.0, 0.0).unwrap();
        assert_eq!(n1, 63);
        assert_eq!(n2, 63);
        // 10% dropout inflates 63 -> ceil(63/0.9) = 70.
        let (d1, _) = sample_size_two_means(0.5, 1.0, 0.05, 0.8, 1.0, 0.1).unwrap();
        assert_eq!(d1, 70);
    }

    #[test]
    fn test_ae_grade_validation() {
        let bad = AdverseEvent {
            subject_id: "s".into(),
            arm: "drug".into(),
            term: "Nausea".into(),
            grade: 9,
            serious: false,
            onset_day: 3,
            outcome: AeOutcome::Recovered,
        };
        assert!(validate_adverse_event(&bad).is_err());
        let death_not_fatal = AdverseEvent {
            grade: 5,
            ..bad.clone()
        };
        assert!(validate_adverse_event(&death_not_fatal).is_err());
    }

    #[test]
    fn test_ae_summary_by_arm() {
        let mk = |sid: &str, arm: &str, serious: bool| AdverseEvent {
            subject_id: sid.into(),
            arm: arm.into(),
            term: "Headache".into(),
            grade: 2,
            serious,
            onset_day: 1,
            outcome: AeOutcome::Recovered,
        };
        let events = vec![
            mk("s1", "drug", false),
            mk("s1", "drug", true),
            mk("s2", "control", false),
        ];
        let sizes: HashMap<String, usize> = [("drug".to_string(), 10), ("control".to_string(), 10)]
            .into_iter()
            .collect();
        let sum = summarize_adverse_events(&events, &sizes).unwrap();
        let drug = sum.iter().find(|s| s.arm == "drug").unwrap();
        assert_eq!(drug.events, 2);
        assert_eq!(drug.serious_events, 1);
        assert_eq!(drug.subjects_with_ae, 1);
        assert!((drug.incidence_per_100 - 10.0).abs() < 1e-12);
    }

    #[test]
    fn test_sae_timeliness() {
        assert!(is_sae_report_timely(20.0, 24.0));
        assert!(!is_sae_report_timely(30.0, 24.0));
    }
}
