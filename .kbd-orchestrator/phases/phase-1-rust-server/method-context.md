# Derived method context

Method: VLBV (project-pin); phase: phase-1-rust-server; revision: 400; status: RESOLVED_REFERENCES.

This is a recovery index, not execution permission. Resolve current canonical decisions and contract before dependent action.

```json
{
  "schemaVersion": 1,
  "kind": "kbd.derived-method-context",
  "generatedAt": "2026-12-20T12:22:51.150Z",
  "authority": "derived-read-only-index; canonical signed decisions, phase binding, contract and governing host policy remain authority",
  "projectId": "a5731dbb-f9fb-41d2-9d99-7576c302c59d",
  "runId": "phase-0-discovery-20261218T185557Z",
  "phaseId": "phase-1-rust-server",
  "sourceRevision": 400,
  "phaseDirectory": ".kbd-orchestrator/phases/phase-1-rust-server",
  "contract": {
    "path": ".kbd-orchestrator/phases/phase-1-rust-server/adopted-contract.json",
    "observation": "observed",
    "sha256": "40f81d48625a86c2b0d1d2be0a7d7198ca900b47c05f415d509822539b77dd8e",
    "contractDigest": "40f81d48625a86c2b0d1d2be0a7d7198ca900b47c05f415d509822539b77dd8e",
    "binding": {
      "contractPath": ".kbd-orchestrator/phases/phase-1-rust-server/contract-amendment-candidate.json",
      "contractDigest": "40f81d48625a86c2b0d1d2be0a7d7198ca900b47c05f415d509822539b77dd8e",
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
      "adoptionDecisionId": "contract-adoption-phase-1-rust-server-40f81d48",
      "bindingRevision": 2,
      "authority": {
        "manifestRaw": "{\"action\":\"amend-contract\",\"approver\":\"travis@tribehealthsolutions.com\",\"contractPath\":\".kbd-orchestrator/phases/phase-1-rust-server/contract-amendment-candidate.json\",\"kind\":\"kbd.scope-authority\",\"namespace\":\"prometheus-kbd-scope-amendment\",\"newContractDigest\":\"40f81d48625a86c2b0d1d2be0a7d7198ca900b47c05f415d509822539b77dd8e\",\"nonce\":\"7199b67268fa1077ae86188b5841a60c\",\"phaseId\":\"phase-1-rust-server\",\"previousContractDigest\":\"3449cfa16b3c6ad0245ccbe60dbb69837f6ef5aedf94a9d6ac11c6360f77de01\",\"projectId\":\"a5731dbb-f9fb-41d2-9d99-7576c302c59d\",\"reason\":\"Correct the vocabulary requirement in p1-chat-minimal: the source requires tokenizer ids below the engine vocabulary size, not equality (248077 against 248320). No scenario, oracle, budget or packet command changes.\",\"runId\":\"phase-0-discovery-20261218T185557Z\",\"scenarioChanges\":{\"added\":[],\"modified\":[],\"removed\":[]},\"schemaVersion\":\"1\",\"timestamp\":\"2026-12-19T22:40:44Z\"}",
        "manifestSha256": "0ad30b249a8b03b5d4643cfe6c7bb9bf5eb531259ccdbc8e5c6b8fae0f31660d",
        "signature": "-----BEGIN SSH SIGNATURE-----\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgsgqOvzJMpDfEY0CKRyfxixLl97\nUxT+bg/r6Jl4BBHFcAAAAecHJvbWV0aGV1cy1rYmQtc2NvcGUtYW1lbmRtZW50AAAAAAAA\nAAZzaGE1MTIAAABTAAAAC3NzaC1lZDI1NTE5AAAAQC6CisVmE0sj8Sy4cO8i0l/wfIR59W\nSIzPRANIRjMN245YysTZl5dWHit8JDz+ZCrSjVyH6LKA6K0bRooAwkAQo=\n-----END SSH SIGNATURE-----\n",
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
