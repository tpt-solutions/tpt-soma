//! Persistence for clinica tables (Phase 4): clinical-trial cohorts and
//! biomarker-discovery results.

use crate::biomarker::BiomarkerResult;
use crate::trial::{AdverseEvent, AeOutcome, validate_adverse_event};
use crate::{ClinicaError, Result};
use sqlx::PgPool;
use uuid::Uuid;

/// Record a clinical-trial cohort definition.
pub async fn insert_clinical_trial_cohort(
    pool: &PgPool,
    trial_name: &str,
    cohort_label: &str,
    inclusion: &[String],
    exclusion: &[String],
) -> Result<Uuid> {
    let id = Uuid::new_v4();
    sqlx::query(
        r#"
        INSERT INTO clinical_trial_cohorts
            (id, trial_name, cohort_label, inclusion_criteria, exclusion_criteria)
        VALUES ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(id)
    .bind(trial_name)
    .bind(cohort_label)
    .bind(serde_json::to_value(inclusion).map_err(|e| ClinicaError::InvalidInput(e.to_string()))?)
    .bind(serde_json::to_value(exclusion).map_err(|e| ClinicaError::InvalidInput(e.to_string()))?)
    .execute(pool)
    .await
    .map_err(ClinicaError::Database)?;
    Ok(id)
}

/// Record a biomarker-association result.
pub async fn record_biomarker(
    pool: &PgPool,
    analysis_name: &str,
    biomarker: &str,
    result: &BiomarkerResult,
) -> Result<Uuid> {
    let id = Uuid::new_v4();
    sqlx::query(
        r#"
        INSERT INTO biomarker_discovery
            (id, analysis_name, biomarker, statistic, p_value, result)
        VALUES ($1, $2, $3, $4, $5, $6)
        "#,
    )
    .bind(id)
    .bind(analysis_name)
    .bind(biomarker)
    .bind(result.statistic)
    .bind(result.p_value)
    .bind(serde_json::json!({ "effect_size": result.effect_size }))
    .execute(pool)
    .await
    .map_err(ClinicaError::Database)?;
    Ok(id)
}

/// Map an [`AeOutcome`] to its stored text form.
fn outcome_str(o: AeOutcome) -> &'static str {
    match o {
        AeOutcome::Recovered => "recovered",
        AeOutcome::Recovering => "recovering",
        AeOutcome::Ongoing => "ongoing",
        AeOutcome::Fatal => "fatal",
        AeOutcome::Unknown => "unknown",
    }
}

/// Record an adverse event (validated before insert).
pub async fn insert_adverse_event(pool: &PgPool, ae: &AdverseEvent) -> Result<Uuid> {
    validate_adverse_event(ae)?;
    let id = Uuid::new_v4();
    sqlx::query(
        r#"
        INSERT INTO adverse_events
            (id, subject_id, arm, term, grade, serious, onset_day, outcome)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        "#,
    )
    .bind(id)
    .bind(&ae.subject_id)
    .bind(&ae.arm)
    .bind(&ae.term)
    .bind(i16::from(ae.grade))
    .bind(ae.serious)
    .bind(i32::try_from(ae.onset_day).map_err(|e| ClinicaError::InvalidInput(e.to_string()))?)
    .bind(outcome_str(ae.outcome))
    .execute(pool)
    .await
    .map_err(ClinicaError::Database)?;
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_biomarker_result_struct() {
        let r = BiomarkerResult {
            statistic: 3.2,
            p_value: 0.001,
            effect_size: 1.1,
        };
        assert_eq!(r.statistic, 3.2);
        assert!(r.p_value < 0.01);
    }
}
