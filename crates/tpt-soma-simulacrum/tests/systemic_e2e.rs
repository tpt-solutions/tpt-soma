//! End-to-end systemic test for the spec's flagship cross-talk example:
//! adipose tissue -> IGF-1 -> breast-tissue proliferation.
//!
//! Exercises the full path (topology build, coupled RK4 integration over the
//! OSG nodes and `cross_talk` edges, and trajectory extraction) and checks the
//! causal contrast between the coupled system and a secretion ablation.
//! Database-backed persistence is covered separately by the `#[ignore]`
//! integration tests that require `TEST_DATABASE_URL`.

use tpt_soma_simulacrum::crosstalk::build_adipose_igf1_breast;

const DT: f64 = 0.05;
const STEPS: usize = 1200; // 60 time units

#[test]
fn adipose_igf1_breast_coupled_reaches_analytic_steady_state() {
    let secretion = 0.8;
    let clearance = 0.2;
    let growth = 0.5;
    let (system, init) = build_adipose_igf1_breast(secretion, clearance, growth);
    let traj = system.simulate(0.0, &init, DT, STEPS);
    let (_, last) = traj.last().expect("trajectory is non-empty");

    // Adipose secretory activity relaxes to 1.0 (its local steady state).
    assert!((last[0] - 1.0).abs() < 1e-6, "adipose = {}", last[0]);

    // IGF-1 steady state: secretion * adipose / clearance = 4.0.
    let igf1_ss = secretion / clearance;
    assert!((last[1] - igf1_ss).abs() < 1e-3, "igf1 = {}", last[1]);

    // Breast proliferation steady state from 0 = -0.05 b + growth * igf1 * (1 - b):
    // b = growth * igf1 / (0.05 + growth * igf1).
    let breast_ss = growth * igf1_ss / (0.05 + growth * igf1_ss);
    assert!((last[2] - breast_ss).abs() < 1e-3, "breast = {}", last[2]);
}

#[test]
fn ablating_adipose_secretion_removes_breast_proliferation() {
    let growth = 0.5;
    let (coupled, init) = build_adipose_igf1_breast(0.8, 0.2, growth);
    let (ablated, _) = build_adipose_igf1_breast(0.0, 0.2, growth);

    let coupled_last = coupled.simulate(0.0, &init, DT, STEPS).pop().unwrap().1;
    let ablated_last = ablated.simulate(0.0, &init, DT, STEPS).pop().unwrap().1;

    // Without secretion, IGF-1 clears and proliferation never starts.
    assert!(ablated_last[1].abs() < 1e-9, "igf1 = {}", ablated_last[1]);
    assert!(ablated_last[2].abs() < 1e-9, "breast = {}", ablated_last[2]);
    // With secretion, proliferation is substantial.
    assert!(coupled_last[2] > 0.9, "breast = {}", coupled_last[2]);
}

#[test]
fn igf1_rises_monotonically_from_zero_under_secretion() {
    let (system, init) = build_adipose_igf1_breast(0.8, 0.2, 0.5);
    let traj = system.simulate(0.0, &init, DT, 200);
    let igf1: Vec<f64> = traj.iter().map(|(_, y)| y[1]).collect();
    assert!(igf1.windows(2).all(|w| w[1] >= w[0] - 1e-12));
    assert!(igf1[0].abs() < 1e-12);
}
