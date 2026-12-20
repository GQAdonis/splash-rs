Feature: A sidecar shares one engine on this Mac
  Local applications find a running rustysplashd sidecar and use its engine
  instead of loading the model again. The sidecar is reachable on loopback only.

  @SIDE-1
  Scenario: Two local applications share one engine
    Given a rustysplashd sidecar that serves the installed model
    And a Rust host program that asks for a managed engine
    When the host streams a chat completion through the library
    Then exactly one engine process runs below the scenario's processes
    And the host reports that it attached to the running engine
    And the host's generation completed

  @SIDE-2
  Scenario: A sidecar is local only
    Given a rustysplashd sidecar that is listening
    When a client connects to the sidecar's port on a non-loopback address of this Mac
    Then the connection is refused
