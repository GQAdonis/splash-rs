Feature: Reasoning and history separation

  @THINK-1
  Scenario: Reasoning and history separation
    Given the reviewed inputs for THINK-1 in an isolated case
    When a client crosses reasoning and preservation flags in both response modes
    Then private reasoning follows the chosen history rule and stays out of content and tools
