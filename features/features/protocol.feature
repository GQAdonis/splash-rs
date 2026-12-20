Feature: The engine frame codec
  The Rust codec reads and writes the engine's frames exactly as upstream
  Splash does. Upstream's own golden frames are the reference.

  @PROTO-1
  Scenario: The codec reproduces upstream's golden frames
    Given upstream's golden frame fixture
    When the codec decodes and re-encodes these client frames
      | frame              |
      | request            |
      | request_image      |
      | request_score      |
      | request_ignore_eos |
      | request_progress   |
      | cancel             |
      | stop               |
      | status_request     |
      | release_request    |
    And the codec decodes every engine event frame
    Then every re-encoded client frame equals the fixture bytes
    And every engine event frame decoded without error
    And the decoded events hold the values the fixture names
      | frame                       | field                   | value           |
      | ready                       | kind                    | ready           |
      | ready                       | max_concurrent_requests | 4               |
      | ready                       | max_context_tokens      | 524288          |
      | ready                       | vision                  | false           |
      | ready                       | vocabulary_size         | 248320          |
      | ready                       | mask_rows               | 9               |
      | ready                       | stop_token_count        | 2               |
      | ready_vision                | kind                    | ready           |
      | ready_vision                | max_concurrent_requests | 4               |
      | ready_vision                | vision                  | true            |
      | ready_vision                | vocabulary_size         | 150144          |
      | ready_vision                | stop_token_count        | 4               |
      | start_failed_memory         | kind                    | start_failed    |
      | start_failed_memory         | failure_kind            | MemoryBudget    |
      | start_failed_memory         | bound                   | MaxMemory       |
      | start_failed_memory         | required_bytes          | 10858659840     |
      | start_failed_memory         | budget_bytes            | 1073741824      |
      | start_failed_memory         | plan_context_tokens     | 0               |
      | start_failed_memory         | message_bytes           | 91              |
      | start_failed_context        | failure_kind            | ContextBudget   |
      | start_failed_context        | bound                   | Disk            |
      | start_failed_context        | plan_context_tokens     | 73721           |
      | start_failed_context        | message_bytes           | 97              |
      | start_failed_host           | failure_kind            | HostMemory      |
      | start_failed_host           | bound                   | DeviceMemory    |
      | start_failed_host           | message_bytes           | 44              |
      | start_failed_command_memory | failure_kind            | CommandMemory   |
      | start_failed_command_memory | bound                   | DeviceMemory    |
      | start_failed_command_memory | message_bytes           | 37              |
      | warming                     | kind                    | warming         |
      | warming                     | steps_done              | 3               |
      | warming                     | steps                   | 9               |
      | start                       | kind                    | start           |
      | start                       | request_id              | 91              |
      | start                       | lane                    | 2               |
      | start                       | matched_prompt_tokens   | 4096            |
      | start                       | prefix_tokens           | 4160            |
      | start                       | state_source            | Disk            |
      | start                       | lost_state              | true            |
      | start                       | reuse_end               | KvWithoutState  |
      | start                       | reuse_end_tokens        | 64              |
      | prompt_progress             | kind                    | prompt_progress |
      | prompt_progress             | request_id              | 91              |
      | prompt_progress             | processed_tokens        | 2048            |
      | prompt_progress             | elapsed_micros          | 123456          |
      | tokens                      | kind                    | tokens          |
      | tokens                      | request_id              | 91              |
      | tokens                      | sequence_offset         | 17              |
      | tokens                      | token_count             | 3               |
      | mask_request_initial        | kind                    | mask_request    |
      | mask_request_initial        | request_id              | 91              |
      | mask_request_initial        | mask_request_id         | 6               |
      | mask_request_initial        | words_per_mask          | 4               |
      | mask_request_initial        | simulation_token_count  | 0               |
      | mask_request_verify         | request_id              | 91              |
      | mask_request_verify         | mask_request_id         | 7               |
      | mask_request_verify         | words_per_mask          | 4               |
      | mask_request_verify         | simulation_token_count  | 3               |
      | mask_request_verify         | parent_count            | 3               |
      | pixels_request              | kind                    | pixels_request  |
      | pixels_request              | request_id              | 91              |
      | pixels_request              | span_count              | 3               |
      | done                        | kind                    | done            |
      | done                        | request_id              | 91              |
      | done                        | reason                  | Stop            |
      | done                        | bounded                 | false           |
      | done                        | prompt_tokens           | 4096            |
      | done                        | completion_tokens       | 512             |
      | done                        | prefill_micros          | 1000            |
      | done                        | decode_micros           | 2000            |
      | done                        | wall_micros             | 3500            |
      | done                        | deduplicated_tokens     | 64              |
      | done                        | drafted_tokens          | 350             |
      | done                        | accepted_draft_tokens   | 280             |
      | done                        | draft_cycles            | 50              |
      | done                        | option_logit_count      | 0               |
      | done_scored                 | request_id              | 91              |
      | done_scored                 | reason                  | Stop            |
      | done_scored                 | completion_tokens       | 0               |
      | done_scored                 | decode_micros           | 0               |
      | done_scored                 | deduplicated_tokens     | 32              |
      | done_scored                 | option_logit_count      | 3               |
      | done_bounded                | request_id              | 91              |
      | done_bounded                | reason                  | Length          |
      | done_bounded                | bounded                 | true            |
      | done_bounded                | completion_tokens       | 63              |
      | error_request               | kind                    | error           |
      | error_request               | failure_class           | RequestError    |
      | error_request               | request_id              | 91              |
      | error_request               | retryable               | true            |
      | error_request               | retry_after_seconds     | 0               |
      | error_request               | capacity_limit          | None            |
      | error_request               | code                    | deadline_exceeded |
      | error_request               | message_bytes           | 24              |
      | error_retry_after           | failure_class           | RequestError    |
      | error_retry_after           | retryable               | true            |
      | error_retry_after           | retry_after_seconds     | 21600           |
      | error_retry_after           | code                    | kv_write_budget |
      | error_capacity              | failure_class           | RequestError    |
      | error_capacity              | retryable               | false           |
      | error_capacity              | capacity_limit          | DiskQuota       |
      | error_capacity              | fits_tokens             | 8191            |
      | error_capacity              | code                    | kv_disk_quota   |
      | error_engine                | failure_class           | EngineUnhealthy |
      | error_engine                | request_id              | 0               |
      | error_engine                | retryable               | false           |
      | error_engine                | code                    | gpu_fault       |
      | error_protocol              | failure_class           | ProtocolFatal   |
      | error_protocol              | request_id              | 0               |
      | error_protocol              | code                    | bad_frame       |
      | status_json                 | kind                    | status_json     |
      | status_json                 | correlation_id          | 808             |
      | status_json                 | json_bytes              | 40              |
