## ADDED Requirements

### Requirement: Reject untrusted HTTP authorities and every Origin

The implementation SHALL meet the following Phase 1 rule for H4. Refuse the request before any endpoint side effect. Accept an approved loopback authority without Origin. Configuration in ApiConfig cannot authorize public hosts.

#### Scenario: A browser supplies Origin or a request uses a missing, duplicate, malformed or unapproved Host

- **WHEN** a browser supplies Origin or a request uses a missing, duplicate, malformed or unapproved Host
- **THEN** Refuse the request before any endpoint side effect. Accept an approved loopback authority without Origin. Configuration in ApiConfig cannot authorize public hosts.
