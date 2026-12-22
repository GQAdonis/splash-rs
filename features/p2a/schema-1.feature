Feature: Isolated constrained answers

  @SCHEMA-1
  Scenario: Isolated constrained answers
    Given the reviewed inputs for SCHEMA-1 in an isolated case
    When four concurrent clients request fifty constrained answers and exercise pattern limits
    Then every answer finishes naturally with its own masks and each timeout is witnessed
