# Bound outstanding engine work and preserve retry advice

Refuse excess work before writing it to the engine. The owner chose upstream's HTTP 503 `frontend_overloaded` with `Retry-After`. Both Managed and Attach expose the typed Rust error `Error::EngineBusy` with a retry delay. A memory release conflict remains HTTP 409 `engine_busy`. Keep existing streams alive and release capacity at termination. The pending limit defaults to 64 and accepts YAML, environment and flag overrides.

The parent B4 packet exercises recovery through ENG-1. Recovery alone cannot establish the response to a full queue.
