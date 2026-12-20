Feature: A Rust application embeds the engine
  A host application links splash-core and generates text in its own process
  tree, with no HTTP server of its own.

  @LIB-1
  Scenario: A Rust host generates text with no HTTP listener
    Given a Rust host program that asks for a managed engine
    When the host streams a chat completion through the library
    Then the host received at least one content event and then one done event
    And the done event reports more than one completion token
    And neither the host nor the engine listens on a TCP port

  @LIB-2
  Scenario: Dropping a stream cancels generation
    Given a Rust host program that asks for a managed engine
    When the host starts a long generation and drops its stream
    Then the engine holds no active request within 30 seconds of the drop
    And the generation did not finish by itself

  @LIB-3
  Scenario: A managed engine does not outlive its host
    Given a Rust host program that asks for a managed engine
    When the host process is killed
    Then the engine process is gone within 30 seconds
