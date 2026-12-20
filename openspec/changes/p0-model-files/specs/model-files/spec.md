## ADDED Requirements

### Requirement: Model file record

The project SHALL record the exact repository name and revision of every model file used in Phase 0.

#### Scenario: Baseline model is named exactly

- **WHEN** a maintainer reads the model section of `docs/discovery/verification.md`
- **THEN** it lists a repository and revision for Qwen4-35B-A3B MLX 6-bit and 4-bit, Qwen3.8-27B and each DFlash2 draft

### Requirement: Draft license finding

The project SHALL record the license of each DFlash2 draft and whether it permits redistribution inside another application.

#### Scenario: License is unclear

- **WHEN** a draft repository states no license or an ambiguous one
- **THEN** the record says so and marks redistribution as unverified
