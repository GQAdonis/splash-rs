# Derived method context

Method: VLBV (project-pin); phase: phase-1-rust-server::p1-review-remediation; revision: 400; status: RESOLVED_REFERENCES.

This is a recovery index, not execution permission. Resolve current canonical decisions and contract before dependent action.

```json
{
  "schemaVersion": 1,
  "kind": "kbd.derived-method-context",
  "generatedAt": "2026-12-20T12:22:51.798Z",
  "authority": "derived-read-only-index; canonical signed decisions, phase binding, contract and governing host policy remain authority",
  "projectId": "a5731dbb-f9fb-41d2-9d99-7576c302c59d",
  "runId": "phase-0-discovery-20261218T185557Z",
  "phaseId": "phase-1-rust-server::p1-review-remediation",
  "sourceRevision": 400,
  "phaseDirectory": ".kbd-orchestrator/phases/phase-1-rust-server/children/p1-review-remediation",
  "contract": {
    "path": ".kbd-orchestrator/phases/phase-1-rust-server/children/p1-review-remediation/adopted-contract.json",
    "observation": "observed",
    "sha256": "d3df4bc2dfe22ef6dafaeb1113e0119420a1f54db3908efaaeaab5d20f529cbf",
    "contractDigest": "5c8ab83fea0871636e2d773719c2195cfa80ffc059546644579e3bbc5b327603",
    "binding": {
      "contractPath": ".kbd-orchestrator/phases/phase-1-rust-server/children/p1-review-remediation/adopted-contract.json",
      "contractDigest": "5c8ab83fea0871636e2d773719c2195cfa80ffc059546644579e3bbc5b327603",
      "scenarioDigests": {
        "CHAT-1": "c3d896fe7c3ed46a95fe2dbaa25b70241a28f0c7f7c7943f1ccb81f5a3396919",
        "ENG-1": "ae22589a1262a3c167c1ef1a50e894d09cac56b2ddaa37a2251327d4a4897d15",
        "LIB-1": "4e6d25d3df4717eaac15510c67c8ebb37e651928e881890b0df23bab8a9f11f8",
        "LIB-2": "fbe741f05676701b75344b04cf53a4b30b9d0f77a60f1b4cc2fb06103fdd7748",
        "LIB-3": "4f1be9c6768c013722b4d802f8ac1095e467cdb4443d1fd82f3740d575254230",
        "PROTO-1": "13bd2e5a6edd78200dc95ef911a2bb8dff27b042585fba7ae9ec9c9a9ae75f92",
        "SIDE-1": "fac69c1e5c36695892c8619a8a70c605b948ede8be0e9ceb52fa5e033d2dac56",
        "SIDE-2": "c79dd53eb7b09dd414d32204260e9668d950820b49b2d8e34c321e07e6313439"
      },
      "planRevision": 1,
      "adoptionDecisionId": "contract-adoption-phase-1-rust-server::p1-review-remediation-5c8ab83f",
      "bindingRevision": 1
    },
    "identity": {
      "projectId": "a5731dbb-f9fb-41d2-9d99-7576c302c59d",
      "runId": "phase-0-discovery-20261218T185557Z",
      "phaseId": "phase-1-rust-server::p1-review-remediation",
      "planRevision": 1,
      "contractDigest": "5c8ab83fea0871636e2d773719c2195cfa80ffc059546644579e3bbc5b327603"
    }
  },
  "selectedMethod": "VLBV",
  "methodSource": "project-pin",
  "deviation": null,
  "methodDecision": null,
  "retiredMethods": [],
  "references": [],
  "includedValue": [
    "The engine frame codec reproduces upstream's golden frames",
    "A user streams a chat completion through rustysplashd with no Python process running",
    "A killed engine yields engine_recovering and service resumes",
    "A Rust host generates text through splash-core with no TCP listener",
    "Dropping a stream stops generation in the engine",
    "A managed engine exits with its host",
    "A second application attaches to a running sidecar and one engine holds the weights",
    "A sidecar accepts loopback connections only"
  ],
  "exclusions": [
    "Tools, structured output, images, reasoning controls (Phase 2a)",
    "Responses, Anthropic Messages, legacy completions (Phase 2b)",
    "Model download and management (Phase 3)",
    "Tenants, authentication, scheduling (Phase 4)",
    "Tailnet binding (Phase 5)",
    "Any comparison with upstream's Python server",
    "Speed thresholds",
    "Any change under vendor/splash"
  ],
  "stage": null,
  "stageAuthority": {
    "operations": [
      "discover/define/plan within governing policy"
    ],
    "implementationComplete": true,
    "verificationAuthority": "separately authorized whole-value-phase boundary required; this index grants none",
    "executableTestAuthoring": "governed by host policy; where that policy is production-first, defer until the complete agreed production work"
  },
  "governingInstructions": [
    {
      "path": "AGENTS.md",
      "observation": "observed",
      "sha256": "f45fb06595e06a8f87501cd34c3c95803ee71ebd5823dd1f85454207dade5c59"
    },
    {
      "path": "CLAUDE.md",
      "observation": "observed",
      "sha256": "f45fb06595e06a8f87501cd34c3c95803ee71ebd5823dd1f85454207dade5c59"
    },
    {
      "path": ".kbd-orchestrator/constraints.md",
      "observation": "observed",
      "sha256": "f0eff84b18b33ebab20117a241fdb4aaa5aae1838147a14841769c31c84cecb8"
    }
  ],
  "effectiveRules": {
    "harness": null,
    "profile": "not-found",
    "files": [
      "AGENTS.md",
      "CLAUDE.md",
      ".kbd-orchestrator/constraints.md"
    ],
    "shadowing": null
  },
  "policyConflicts": [],
  "candidateAndEvidence": {
    "freshness": "Per-scenario invalidationKeys; a new engine commit or any source change invalidates every scenario.",
    "paths": [
      "boundary-results.json",
      "docs/discovery/evidence"
    ]
  },
  "budgets": {
    "adopted": {
      "timeMinutes": 900,
      "toolCalls": 600,
      "repairAttempts": 3,
      "noProgressLimit": 2,
      "firstRunFailures": 4,
      "tokenBudget": "UNKNOWN",
      "tokenFallback": "toolCalls ceiling",
      "exhaustion": "checkpoint and BLOCKED; never a silent PASS"
    },
    "consumption": "UNKNOWN; recover original canonical/evidence receipts before execution"
  },
  "unresolved": {
    "boundaryObligations": {
      "change:p0-baseline": {
        "key": "change:p0-baseline",
        "receiptId": "e44f16ebe480556eeef3c028bddec3b7e5b3d3167c7e07d7123e6ea09743ec38",
        "boundary": "change",
        "subject": "p0-baseline",
        "sourceRevision": 118,
        "exactSignal": "Starting change 5 out of 7: Record the upstream baseline on the target Mac"
      },
      "change:p1-behaviour-scenarios": {
        "key": "change:p1-behaviour-scenarios",
        "receiptId": "4baeec219956a4dcb80c62316575a036425a2bcfd9baecd1da25a18a6e98562a",
        "boundary": "change",
        "subject": "p1-behaviour-scenarios",
        "sourceRevision": 298,
        "exactSignal": "Starting change 8 out of 8: Write the Phase 1 behaviour scenarios and take the first baseline"
      },
      "phase:phase-1-rust-server": {
        "key": "phase:phase-1-rust-server",
        "receiptId": "2fcc34daca3d52fe83eec9975a03dcf632bdbd226a97f9a7e10834445aed3108",
        "boundary": "phase",
        "subject": "phase-1-rust-server",
        "sourceRevision": 131,
        "exactSignal": "Starting phase 2 out of 2: A Rust server drives the engine"
      },
      "phase:phase-1-rust-server::p1-review-remediation": {
        "key": "phase:phase-1-rust-server::p1-review-remediation",
        "receiptId": "420978112ff20577f7505c6fe71b68a3639be65a6f51585e68089987a7115aa0",
        "boundary": "phase",
        "subject": "phase-1-rust-server::p1-review-remediation",
        "sourceRevision": 313,
        "exactSignal": "Starting phase 1 out of 1: p1-review-remediation"
      }
    },
    "blockers": [
      {
        "id": "p1-scenario-amendment-signature",
        "summary": "Phase 1 S1–S3 require Travis's signature on the parent amendment before adopting the candidate. B4 approval remains separate.",
        "resolved": false,
        "resolution": null,
        "class": "approval-wait",
        "evidenceRef": ".kbd-orchestrator/phases/phase-1-rust-server/amendments/review-remediation.json"
      },
      {
        "id": "p1r-exit-signature",
        "summary": "Child Execute has 8/8 changes. Travis must sign the return-to-parent manifest for KBD-EXIT-p1-review-remediation-return-to-parent before reflection and child exit. All eight outcomes remain unexercised. No B4 authority.",
        "resolved": false,
        "resolution": null,
        "class": "approval-wait",
        "evidenceRef": ".kbd-orchestrator/phases/phase-1-rust-server/children/p1-review-remediation/amendments/return-to-parent.json"
      }
    ],
    "instruction": "Unknown side effects require reconciliation before retry, not a fresh attempt assumption."
  },
  "preserve": [
    "latest non-superseded method decision and retiredMethods; old commands/memory are context only",
    "original contract snapshots, evidence and source/build/configuration/fixture/assertion identity",
    "all budget consumption/high-water marks, including UNKNOWN prior usage; never reset on recovery",
    "unresolved effects and cleanup/receipt obligations; reconcile uncertain effects before retry"
  ],
  "hostCapabilities": {
    "platform": "darwin",
    "nodeVersion": "v24.21.0",
    "observedInterfaces": [
      "canonical status",
      "typed phase disposition",
      "project-owned file identity"
    ],
    "executionInterception": "not provided by this helper",
    "commandInventoryIsPermission": false
  },
  "control": {
    "mode": "instruction-only",
    "observed": [
      "canonical references and file identities"
    ],
    "enforced": [
      "only named existing signed runtime mutations; no generic shell/tool interception claimed"
    ],
    "unsupported": [
      "universal model obedience or arbitrary tool interception"
    ]
  },
  "status": "RESOLVED_REFERENCES",
  "blockers": []
}
```
