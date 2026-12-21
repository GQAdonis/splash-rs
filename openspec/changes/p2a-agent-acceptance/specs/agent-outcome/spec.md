## ADDED Requirements

### Requirement: Dependent local tools

UAR MUST use the selected provider without fallback. Require successful ordered calls, unique IDs and linked replays. Accept neither provider validation nor an answer guessed without tools. Require exactly one successful result for each tool and no additional execution per run. Confirm a wrong place ID cannot obtain weather.

#### Scenario: AGENT-1 Receive a weather answer grounded in both local results with recorded usage

- **GIVEN** UAR operator using the isolated Phase 2a profile
- **WHEN** A person starts an isolated run against the anonymous catalog's model with only the two approved local tools
- **THEN** the first result supplies the place ID to the second call and the answer contains the canonical district and measurement, with exact usage totals across server turns
- **AND** Require both local receipts and exact dependent ID, both facts in memory and non-null matching usage sums. Reject any silent fallback, duplicate, missing or conflicting ID.

#### Scenario: A wrong place identifier

- **WHEN** the weather tool receives an ID other than the preceding lookup's ID
- **THEN** it refuses the request and the run cannot qualify as a successful answer

#### Scenario: Provider and result attribution

- **WHEN** the operator starts the two synthetic jobs through the weather catalog
- **THEN** each run advertises weather__lookup_place and weather__lookup_weather, obtains one result per call and links it by ID and index
- **AND** the final district and Celsius measurement and the input, output and total token sums match the independent ledger

#### Scenario: AGENT-1 production evidence and controls

- **WHEN** the operator observes the full case through the production entry
- **THEN** Record actual engine Done input and output for every turn independently over the private pipe and correlate request IDs with provider calls, usage chunks and the AG-UI terminal record. Before the two successful jobs run one separate call through the same local MCP server using invalid ID wx-invalid. Require explicit refusal, zero weather data and no change to job state. Add one separate isolated cross-job refusal before the valid runs. Establish Vale Orchard then supply the valid Cedar ID wx-582k to the real weather tool in that same session.
- **AND** Require anonymous model discovery as in WIRE-1. Both successful jobs must use its returned model. Match positive input and output counts for each actual turn to independent Done counters. Check each sum, then the aggregate across exactly those turns. Include no hidden retries, other jobs or missing usage. Require refusal with no weather data or state change for both invalid and foreign IDs, independent of the successful jobs.

Evidence is required through Authenticated POST /api/uar/runs then GET /api/uar/runs/{run_id}/stream through default AG-UI, with RustySplash as sole provider. One pinned client and task only. Synthetic local data does not establish live weather access. Missing independent references block this claim.
