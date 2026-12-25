# tpt-soma-pathos

Computational pathology for `tpt-soma`: models of disease processes built on the platform's clinical, CGM, and omics data. The current release covers metabolic and endocrine modeling, with initial oncology, longevity, cardiovascular, autoimmune, and infectious-disease modules.

Part of the [`tpt-soma`](https://github.com/tpt-soma/tpt-soma) multi-scale computational physiology platform.

## Status

Pre-release (`0.1.0`, not yet published). These are initial, proxy-level models: useful for research exploration, not for clinical decisions. See [CHANGELOG.md](CHANGELOG.md).

## Overview

Pathos is the disease scale. It is organized by disease domain, not by organ, and it draws on the same underlying physiology. The modules are:

| Module | Domain | Status |
|--------|--------|--------|
| `metabolic` | Insulin resistance, metabolic syndrome, combined risk scores | Initial implementation |
| `oncology` | Tumor microenvironment and immunotherapy response | Initial implementation |
| `longevity` | Phenotypic age and senescence | Initial implementation |
| `cardiovascular` | Cardiovascular risk | Initial implementation |
| `autoimmune` | Disease activity (DAS28) | Initial implementation |
| `infectious` | Transmission and herd immunity | Initial implementation |

## Functions

### Metabolic and endocrine

- `homa_ir(glucose_mgdl, insulin_uiuml)`: HOMA-IR insulin-resistance index.
- `metabolic_syndrome_assessment`: classifies a `MetabolicSyndromeInput` (waist circumference, sex, triglycerides, HDL, blood pressure, fasting glucose, and blood-pressure medication use) into a `MetabolicSyndromeResult`, following NCEP ATP III criteria.
- `insulin_resistance_risk_score(homa_ir, tir_percent)`: combines HOMA-IR with time-in-range from CGM data.

### Oncology

- `tme_immunosuppression_score(m2_macrophage_fraction, cd8_tcell_fraction)`
- `immunotherapy_response_proxy(tme_score, tmb_proxy)`

### Longevity

- `phenotypic_age_proxy(...)`
- `senescence_index(chronological_age, phenotypic_age)`

### Cardiovascular

- `ascvd_10yr_risk_proxy(...)`

### Autoimmune

- `das28_crp(tjc28, sjc28, crp_mg_l, global_health)` and `das28_category(score)` for rheumatoid arthritis disease activity.

### Infectious disease

- `r0_from_growth_rate(growth_rate, mean_infectious_days)`
- `herd_immunity_threshold(r0)`
- `final_epidemic_size(r0)`

## Usage

```rust
use tpt_soma_pathos::metabolic::homa_ir;

fn main() -> Result<(), tpt_soma_pathos::PathosError> {
    let ir = homa_ir(95.0, 8.0)?;
    println!("HOMA-IR: {ir:.2}");
    Ok(())
}
```

## Error handling

Inputs outside a model's valid range are rejected with `PathosError` rather than producing a value. Each function documents the range it expects.

## Testing

```bash
cargo test -p tpt-soma-pathos
```

Each module has unit tests for its formulas and edge cases.

## Dependencies on other crates

`tpt-soma-core`, `tpt-soma-capability`, and `tpt-soma-audit`.

## License

Licensed under either of [MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE) at your option.
