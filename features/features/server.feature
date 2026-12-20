Feature: A Rust server drives the engine
  One user chats with the installed model through rustysplashd on this Mac.
  No Python process takes part.

  @CHAT-1
  Scenario: A single user chats without Python
    Given a rustysplashd that serves the installed model
    When a client streams a chat completion
    Then the stream carries at least two content chunks
    And the stream ends with a finish reason of stop or length
    And the stream's last event is the done marker
    And the usage reports more than one completion token
    And no process named python runs below the server
    And the measured usage and timings are written as evidence

  @ENG-1
  Scenario: The engine recovers from a crash
    Given a rustysplashd that serves the installed model
    When the engine process is killed while a client streams a chat completion
    And the client waits for the server to be ready again
    And the client sends a new chat completion
    Then the interrupted stream ends with the error code engine_recovering
    And the server became ready again
    And the new chat completion returns 200 with more than one completion token
