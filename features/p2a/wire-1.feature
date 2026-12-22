Feature: Finish usage and failure delivery

  @WIRE-1
  Scenario: Finish usage and failure delivery
    Given the reviewed inputs for WIRE-1 in an isolated case
    When a client discovers the model, receives both response modes and loses an engine
    Then finish timing and usage match the frames and a broken stream reports the failure
