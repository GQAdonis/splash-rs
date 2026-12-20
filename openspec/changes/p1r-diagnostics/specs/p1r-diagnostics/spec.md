## ADDED Requirements

### Requirement: Align status, subscription and CLI diagnostics

The implementation SHALL meet the following Phase 1 rule for L1 L3 L5 L6 L8 L13 L14. Preserve unknown state compatibility. Avoid stale retry advice and duplicate watch notifications. Keep nested engine JSON out of Debug. Resolve settings once, reject invalid logging, distinguish CLI failures and handle hangup. Remove confirmed unused workspace declarations.

#### Scenario: A client observes a future state or recovery, or an operator supplies invalid logging settings

- **WHEN** a client observes a future state or recovery, or an operator supplies invalid logging settings
- **THEN** Preserve unknown state compatibility. Avoid stale retry advice and duplicate watch notifications. Keep nested engine JSON out of Debug. Resolve settings once, reject invalid logging, distinguish CLI failures and handle hangup. Remove confirmed unused workspace declarations.
