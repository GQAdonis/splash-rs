## ADDED Requirements

### Requirement: Preserve request errors, cancellation and resolved configuration

The implementation SHALL meet the following Phase 1 rule for M1 M2 M3 M4 M5 M6 M7 M8 M10 M12. Preserve typed errors, counts and retry hints. Only the caller may see engine text. Correlate safe logs by request ID. Own tasks and reap children. Bound shutdown and honor repeat signals. Centralize refused fields. Make extensible API types non-exhaustive. Print safe effective settings with defaults below YAML, environment and flags. Default body limit is 32 MiB.

#### Scenario: An attached client encounters an error, a host shuts down during recovery or an operator layers configuration

- **WHEN** an attached client encounters an error, a host shuts down during recovery or an operator layers configuration
- **THEN** Preserve typed errors, counts and retry hints. Only the caller may see engine text. Correlate safe logs by request ID. Own tasks and reap children. Bound shutdown and honor repeat signals. Centralize refused fields. Make extensible API types non-exhaustive. Print safe effective settings with defaults below YAML, environment and flags. Default body limit is 32 MiB.
