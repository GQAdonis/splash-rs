# Derived method context

Method: VLBV (project-pin); phase: phase-1-rust-server; revision: 484; status: BLOCKED.

This is a recovery index, not execution permission. Resolve current canonical decisions and contract before dependent action.

```json
{
  "schemaVersion": 1,
  "kind": "kbd.derived-method-context",
  "generatedAt": "2026-12-20T14:13:46.455Z",
  "authority": "derived-read-only-index; canonical signed decisions, phase binding, contract and governing host policy remain authority",
  "projectId": "a5731dbb-f9fb-41d2-9d99-7576c302c59d",
  "runId": "phase-0-discovery-20261218T185557Z",
  "phaseId": "phase-1-rust-server",
  "sourceRevision": 484,
  "phaseDirectory": ".kbd-orchestrator/phases/phase-1-rust-server",
  "contract": {
    "path": ".kbd-orchestrator/phases/phase-1-rust-server/adopted-contract.json",
    "observation": "observed",
    "sha256": "40f81d48625a86c2b0d1d2be0a7d7198ca900b47c05f415d509822539b77dd8e",
    "contractDigest": "40f81d48625a86c2b0d1d2be0a7d7198ca900b47c05f415d509822539b77dd8e",
    "binding": {
      "contractPath": ".kbd-orchestrator/phases/phase-1-rust-server/review-amendment-candidate.json",
      "contractDigest": "016f4a8fc0b0905d251d48a3e389eed25397314a146b2871bdd0584f78964e8c",
      "scenarioDigests": {
        "CHAT-1": "7492067204290a78af5ffda078002476b198fd292115bc9401fc6f1ec116c1df",
        "ENG-1": "c2700ee2e4bb020d1aa968f5e21b94fb4d940ddef72d2ecec6ff77b56de3962f",
        "LIB-1": "def7aa40e9afd3cacf6383b2cb9c49df908b5d761cca7478a6418378e0497214",
        "LIB-2": "6d74f831a6b4660be2a22af9472c5f7a58e3ebdb56fe4a3ed1c12b607ec9f000",
        "LIB-3": "89037e1fc6900e33cfb7e88c730969ab683150ad66dd9a8c21ae43c7ba20acf7",
        "PROTO-1": "9e888a34845fe38d0954f052bfc3ec4b0135a192431373419f3e994e5ac96ddd",
        "SIDE-1": "bcd8e7088863075302189ca1091650ffc6d2c9129f36fb55390cab1a94724822",
        "SIDE-2": "a6d86621442d54861d4f550bcb2d0888cfc74bfdfba883f0e5cb70bde706298e"
      },
      "planRevision": 1,
      "adoptionDecisionId": "contract-adoption-phase-1-rust-server-016f4a8f",
      "bindingRevision": 3,
      "amendedScenarios": [
        "CHAT-1",
        "ENG-1",
        "LIB-1",
        "LIB-2",
        "LIB-3",
        "PROTO-1",
        "SIDE-1",
        "SIDE-2"
      ],
      "authority": {
        "manifestRaw": "{\"action\":\"amend-contract\",\"approver\":\"travis@tribehealthsolutions.com\",\"contractPath\":\".kbd-orchestrator/phases/phase-1-rust-server/review-amendment-candidate.json\",\"kind\":\"kbd.scope-authority\",\"namespace\":\"prometheus-kbd-scope-amendment\",\"newContractDigest\":\"016f4a8fc0b0905d251d48a3e389eed25397314a146b2871bdd0584f78964e8c\",\"nonce\":\"ed1c685ae6f49b7e2f7275705fb06f08\",\"phaseId\":\"phase-1-rust-server\",\"previousContractDigest\":\"40f81d48625a86c2b0d1d2be0a7d7198ca900b47c05f415d509822539b77dd8e\",\"projectId\":\"a5731dbb-f9fb-41d2-9d99-7576c302c59d\",\"reason\":\"Distinguish control rejection from harness failure, observe engine cancellation explicitly and bind the executed reference artifacts to the recorded build. Use the Codex handoff route.\",\"runId\":\"phase-0-discovery-20261218T185557Z\",\"scenarioChanges\":{\"added\":[],\"modified\":[\"CHAT-1\",\"ENG-1\",\"LIB-1\",\"LIB-2\",\"LIB-3\",\"PROTO-1\",\"SIDE-1\",\"SIDE-2\"],\"removed\":[]},\"schemaVersion\":\"1\",\"timestamp\":\"2026-12-20T11:45:41Z\"}",
        "manifestSha256": "5033283aea04543455a49db486369a99d50c1a9802357c4089835f899afc89bb",
        "signature": "-----BEGIN SSH SIGNATURE-----\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgsgqOvzJMpDfEY0CKRyfxixLl97\nUxT+bg/r6Jl4BBHFcAAAAecHJvbWV0aGV1cy1rYmQtc2NvcGUtYW1lbmRtZW50AAAAAAAA\nAAZzaGE1MTIAAABTAAAAC3NzaC1lZDI1NTE5AAAAQL8X/77X0U6HiRTaoYr+tIA1nBgG6H\nD1AvSb2rxLYJWgRkwKWvGPvth10T3oqguJK9VdwXyfRBVLDfU/V7LFGQk=\n-----END SSH SIGNATURE-----\n",
        "approver": "travis@tribehealthsolutions.com",
        "namespace": "prometheus-kbd-scope-amendment",
        "allowedSignersSha256": "4c32adefb70e281e6c78f3ecb562088ef82209c54a9a01b1ed630ba3ed78a573"
      }
    },
    "identity": {
      "phaseId": "phase-1-rust-server",
      "projectId": "a5731dbb-f9fb-41d2-9d99-7576c302c59d",
      "runId": "phase-0-discovery-20261218T185557Z"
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
    "implementationComplete": false,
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
      "exhaustion": "checkpoint and BLOCKED; never a silent PASS",
      "firstRunFailures": 4,
      "noProgressLimit": 2,
      "repairAttempts": 3,
      "timeMinutes": 900,
      "tokenBudget": "UNKNOWN",
      "tokenFallback": "toolCalls ceiling",
      "toolCalls": 600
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
        "id": "p1-lib-1-resource",
        "summary": "KBD blocked LIB-1 before dispatch due to concurrent Cargo/rustc processes. No scenario failure or product repair. Resume at packet command 12 only after owner approval and resource availability. Preserve Clippy and three successful pairs.",
        "resolved": false,
        "resolution": null,
        "class": "resource-wait",
        "evidenceRef": "docs/discovery/evidence/2026-12-20-p1-boundary/b5-2-016f4a8f/scn-lib-1/blocked.json"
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
  "status": "BLOCKED",
  "blockers": [
    "contract missing canonical binding or changed since adoption"
  ]
}
```
