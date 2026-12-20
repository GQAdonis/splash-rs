# Derived method context

Method: VLBV (project-pin); phase: phase-1-rust-server; revision: 181; status: RESOLVED_REFERENCES.

This is a recovery index, not execution permission. Resolve current canonical decisions and contract before dependent action.

```json
{
  "schemaVersion": 1,
  "kind": "kbd.derived-method-context",
  "generatedAt": "2026-12-19T22:03:51.075Z",
  "authority": "derived-read-only-index; canonical signed decisions, phase binding, contract and governing host policy remain authority",
  "projectId": "a5731dbb-f9fb-41d2-9d99-7576c302c59d",
  "runId": "phase-0-discovery-20261218T185557Z",
  "phaseId": "phase-1-rust-server",
  "sourceRevision": 181,
  "phaseDirectory": ".kbd-orchestrator/phases/phase-1-rust-server",
  "contract": {
    "path": ".kbd-orchestrator/phases/phase-1-rust-server/adopted-contract.json",
    "observation": "observed",
    "sha256": "3e7093210d36421fb53705d1a7565b4f7e628bbd70b41f54e1135d36b21481ac",
    "contractDigest": "3449cfa16b3c6ad0245ccbe60dbb69837f6ef5aedf94a9d6ac11c6360f77de01",
    "binding": {
      "contractPath": ".kbd-orchestrator/phases/phase-1-rust-server/adopted-contract.json",
      "contractDigest": "3449cfa16b3c6ad0245ccbe60dbb69837f6ef5aedf94a9d6ac11c6360f77de01",
      "scenarioDigests": {
        "CHAT-1": "096ebadaee67e9c3de7c2c29ce43389c95eb8169e13506a3e001cd3aeb923b05",
        "ENG-1": "c5f58fa8c2b912afd203da8c8e4622e42944cfa674b28374ecdbfe7ab8ac36d0",
        "LIB-1": "d1e2d8d627e5e3211268a7460809ab3e775013617d4391589d47f44a54ce1f45",
        "LIB-2": "bee5a48d8fa404161c798a289d7ff6ac3631181eac0e9b1c4f19453e59f7a442",
        "LIB-3": "14db4d6370a8e9d17fd9e33282f4b2972a567aac14572aadbdb13e6669fde3f0",
        "PROTO-1": "89653225d659a51b3c07a2be911ff79a6daaee324590af919749d7cbfe28ef70",
        "SIDE-1": "9d446df960b1ede117da1df3109857aec3d5b083784eb67777a9a5a1ee5a205f",
        "SIDE-2": "4f54a86768a9558adad819cceff92a78b7b71c87b3877fc0e3a085f000820609"
      },
      "planRevision": 1,
      "adoptionDecisionId": "contract-adoption-phase-1-rust-server-3449cfa1",
      "bindingRevision": 1
    },
    "identity": {
      "projectId": "a5731dbb-f9fb-41d2-9d99-7576c302c59d",
      "runId": "phase-0-discovery-20261218T185557Z",
      "phaseId": "phase-1-rust-server",
      "planRevision": 1,
      "contractDigest": "3449cfa16b3c6ad0245ccbe60dbb69837f6ef5aedf94a9d6ac11c6360f77de01"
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
  "stage": "execute",
  "stageAuthority": {
    "operations": [
      "author agreed production without generated-code verification"
    ],
    "implementationComplete": false,
    "verificationAuthority": "separately authorized whole-value-phase boundary required; this index grants none",
    "executableTestAuthoring": "governed by host policy; where that policy is production-first, defer until the complete agreed production work"
  },
  "governingInstructions": [
    {
      "path": "AGENTS.md",
      "observation": "observed",
      "sha256": "d18b745f0a0b8def9e2325f789bafcd3649cdb32acaffecebf66ed9974e00dba"
    },
    {
      "path": "CLAUDE.md",
      "observation": "observed",
      "sha256": "d18b745f0a0b8def9e2325f789bafcd3649cdb32acaffecebf66ed9974e00dba"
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
      "phase:phase-1-rust-server": {
        "key": "phase:phase-1-rust-server",
        "receiptId": "2fcc34daca3d52fe83eec9975a03dcf632bdbd226a97f9a7e10834445aed3108",
        "boundary": "phase",
        "subject": "phase-1-rust-server",
        "sourceRevision": 131,
        "exactSignal": "Starting phase 2 out of 2: A Rust server drives the engine"
      }
    },
    "blockers": [],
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
    "nodeVersion": "v26.5.0",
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
