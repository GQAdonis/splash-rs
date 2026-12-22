Feature: Dependent local tools

  @AGENT-1
  Scenario: Dependent local tools
    Given the reviewed inputs for AGENT-1 in an isolated case
    When the isolated UAR provider runs both jobs after refusing invalid and foreign IDs
    Then both answers depend on the right weather executions and account for every turn
