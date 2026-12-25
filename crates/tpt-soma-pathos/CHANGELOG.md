# Changelog

All notable changes to `tpt-soma-pathos` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this crate uses [Semantic Versioning](https://semver.org/). Until 1.0.0, minor versions may include breaking changes.

## [Unreleased]

### Added

- `metabolic` module: `homa_ir`, `metabolic_syndrome_assessment` (NCEP ATP III criteria, `MetabolicSyndromeInput` and `MetabolicSyndromeResult`), and `insulin_resistance_risk_score` combining HOMA-IR with time-in-range.
- `oncology` module: `tme_immunosuppression_score` and `immunotherapy_response_proxy`.
- `longevity` module: `phenotypic_age_proxy` and `senescence_index`.
- `cardiovascular` module: `ascvd_10yr_risk_proxy`.
- `autoimmune` module: `das28_crp` and `das28_category` (`Das28Category`).
- `infectious` module: `r0_from_growth_rate`, `herd_immunity_threshold`, and `final_epidemic_size`.
- `PathosError` and `Result` alias at the crate root.
- Data-class identifiers for biomarker, clinical-trial, and pathos finding data.

### Known limitations

- The oncology, longevity, cardiovascular, autoimmune, and infectious models are proxies built from summary inputs. They are not validated clinical risk models.
