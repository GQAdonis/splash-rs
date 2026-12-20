## ADDED Requirements

### Requirement: Verification record

`docs/discovery/verification.md` SHALL answer each item the plan marks `[V]`, with its evidence, or mark it unverified with the reason.

#### Scenario: Headscale is unavailable

- **WHEN** the peer identity lookup cannot be tried
- **THEN** the item is marked unverified, not answered from documentation

### Requirement: In-process finding

`docs/discovery/inprocess-feasibility.md` SHALL state go, no-go or needs-upstream-change for linking the engine in-process, with the source evidence.

#### Scenario: Engine has global state

- **WHEN** the source shows process-wide state that blocks two engines in one process
- **THEN** the finding names the files and says what upstream change would be needed
