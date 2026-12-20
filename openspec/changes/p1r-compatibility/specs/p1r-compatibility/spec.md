## ADDED Requirements

### Requirement: Confirm pinned call sites and enforce shared template safety

The implementation SHALL meet the following Phase 1 rule for F. Require ChatTemplate to be Send and Sync at compile time. Read pinned futures, clap, streaming disconnect and lint behavior. Record all unresolved calls. Do not claim runtime disconnect or lint results by inspection.

#### Scenario: The workspace builds at the approved boundary

- **WHEN** the workspace builds at the approved boundary
- **THEN** Require ChatTemplate to be Send and Sync at compile time. Read pinned futures, clap, streaming disconnect and lint behavior. Record all unresolved calls. Do not claim runtime disconnect or lint results by inspection.
