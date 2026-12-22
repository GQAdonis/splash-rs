Feature: Equivalent public chat results

  @HOST-1
  Scenario: Equivalent public chat results
    Given the reviewed inputs for HOST-1 in an isolated case
    When an application makes the same rich requests through Managed and Attach
    Then typed failures, usage, media, deadlines and engine ownership survive the mode change
