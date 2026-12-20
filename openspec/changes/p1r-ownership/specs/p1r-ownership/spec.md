## ADDED Requirements

### Requirement: Reserve engine ownership before binding or loading

The implementation SHALL meet the following Phase 1 rule for H1 H2 H7 M13 L4. Acquire the stable exclusive engine.lock before bind and spawn. Hold ownership through teardown. Advertise only the current owner. Attach only to a live published sidecar or refuse without a second launch. A free lock permits restart. Retain explicit or adjacent lookup and boolean exclusivity.

#### Scenario: Two launches share a home, a stale PID is reused, or the port is occupied

- **WHEN** two launches share a home, a stale PID is reused, or the port is occupied
- **THEN** Acquire the stable exclusive engine.lock before bind and spawn. Hold ownership through teardown. Advertise only the current owner. Attach only to a live published sidecar or refuse without a second launch. A free lock permits restart. Retain explicit or adjacent lookup and boolean exclusivity.
