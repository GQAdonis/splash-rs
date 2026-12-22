Feature: Render and replay typed tool calls

  @TOOL-1
  Scenario: Render and replay typed tool calls
    Given the reviewed inputs for TOOL-1 in an isolated case
    When a client requests complete and streamed calls and replays their results
    Then rendering, typed arguments, indexed fragments, finish reasons and replay agree
