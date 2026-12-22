Feature: Ordered offline media

  @MEDIA-1
  Scenario: Ordered offline media
    Given the reviewed inputs for MEDIA-1 in an isolated case
    When a reader submits inline pictures, pages and prohibited or excessive inputs
    Then page facts and pixels stay ordered, the worker is confined and failures release resources
