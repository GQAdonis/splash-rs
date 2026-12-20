## ADDED Requirements

### Requirement: Refuse work before engine termination

The implementation SHALL meet the following Phase 1 rule for H6. Refuse queued and future commands before terminating the child. Publish failure before terminal cleanup, bound the wait and retain recovery behavior for recoverable faults.

#### Scenario: Shutdown or terminal failure races with a queued call

- **WHEN** shutdown or terminal failure races with a queued call
- **THEN** Refuse queued and future commands before terminating the child. Publish failure before terminal cleanup, bound the wait and retain recovery behavior for recoverable faults.
