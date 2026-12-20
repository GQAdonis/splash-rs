## ADDED Requirements

### Requirement: Bound outstanding engine work and return engine_busy

The implementation SHALL meet the following Phase 1 rule for H5. Refuse additional work before writing it with typed retryable engine_busy. Keep existing streams alive and release capacity at termination. Expose the configurable limit of 64 through all configuration sources.

#### Scenario: A 65th request reaches a full default engine

- **WHEN** a 65th request reaches a full default engine
- **THEN** Refuse additional work before writing it with typed retryable engine_busy. Keep existing streams alive and release capacity at termination. Expose the configurable limit of 64 through all configuration sources.
