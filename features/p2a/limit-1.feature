Feature: Bounded admission and recovery

  @LIMIT-1
  Scenario: Bounded admission and recovery
    Given the reviewed inputs for LIMIT-1 in an isolated case
    When local clients hold uploads, exhaust both budgets and disconnect during work
    Then the service enforces each deadline and capacity limit and releases charges at last use
