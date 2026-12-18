# Goals

- Fork incoai/splash under GQAdonis and vendor it at vendor/splash as a git submodule (prerequisite, Section 11 item 1)
- Build the vendored engine with its own Makefile on the target Mac and record toolchain versions
- Document the server-to-engine boundary in docs/discovery/engine-protocol.md (transport, framing, message types, lifecycle, errors, restart)
- Inventory the Python in docs/discovery/python-inventory.md, locating tokenization, sampling, image preprocessing and weight conversion
- Record the upstream baseline in docs/discovery/baseline.md (decode/prefill at short, 32K, 128K; cached TTFT; throughput at 1, 2, 4, 8 concurrent; memory plan)
- Capture reference transcripts from the upstream server for the Section 9 scenario set
- Verify each [V] item and record answers in docs/discovery/verification.md
- Check DFlash2 draft model licenses, including redistribution inside another application
- Assess the D8 in-process path in docs/discovery/inprocess-feasibility.md with a go, no-go or needs-upstream-change finding
- Exit: four discovery documents exist; D2 confirmed or flipped; baseline recorded; Travis has reviewed the Section 11 open decisions
