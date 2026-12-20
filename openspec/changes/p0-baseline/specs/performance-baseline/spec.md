## ADDED Requirements

### Requirement: Baseline record

`docs/discovery/baseline.md` SHALL record, for the unmodified pinned engine on the target Mac, decode and prefill speed at short, 32K and 128K prompts, cached time to first token, throughput at 1, 2, 4 and 8 concurrent requests and the memory plan.

#### Scenario: A measurement could not be taken

- **WHEN** a run fails or the memory plan cannot hold a context
- **THEN** the table shows the failure and its cause instead of a number

### Requirement: Display-stall check

The baseline SHALL record whether macOS aborted a GPU command at 32K and 128K prompts and the prefill bound in effect.

#### Scenario: An abort occurs

- **WHEN** the engine reports an interactivity abort during a long prompt
- **THEN** the record gives the prompt size, the bound before and after, and whether the request completed

### Requirement: Model decision input

The baseline SHALL give the 6-bit and 4-bit Qwen4-35B-A3B results side by side.

#### Scenario: 6-bit does not load

- **WHEN** the pinned engine refuses the 6-bit file
- **THEN** the record says so and reports 4-bit only
