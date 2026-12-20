## ADDED Requirements

### Requirement: Reference transcripts

The project SHALL hold, for each scenario in the Section 9 set, the raw request, the raw response and the rendered prompt from the upstream server at the pinned commit.

#### Scenario: A scenario cannot be captured

- **WHEN** upstream rejects or fails a scenario
- **THEN** the folder records the request and the failure

### Requirement: Synthetic content only

Reference transcripts SHALL contain only synthetic prompts written for this purpose.

#### Scenario: Transcript review

- **WHEN** a maintainer reads the transcript folder
- **THEN** no prompt comes from a real user or a private document
