## ADDED Requirements

### Requirement: Keep Axum serving inside splash-api

The implementation SHALL meet the following Phase 1 rule for H3. The daemon SHALL pass its listener and shutdown signal to splash-api. Only splash-api depends on Axum. Preserve graceful shutdown and error propagation.

#### Scenario: A daemon serves the public chat endpoint and receives shutdown

- **WHEN** a daemon serves the public chat endpoint and receives shutdown
- **THEN** The daemon SHALL pass its listener and shutdown signal to splash-api. Only splash-api depends on Axum. Preserve graceful shutdown and error propagation.
