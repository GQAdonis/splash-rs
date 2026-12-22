# Derived method context

Method: VLBV (project-pin); phase: phase-2a-chat-completions-parity; revision: 765; status: RESOLVED_REFERENCES.

This is a recovery index, not execution permission. Resolve current canonical decisions and contract before dependent action.

```json
{
  "schemaVersion": 1,
  "kind": "kbd.derived-method-context",
  "generatedAt": "2026-12-22T04:21:04.075Z",
  "authority": "derived-read-only-index; canonical signed decisions, phase binding, contract and governing host policy remain authority",
  "projectId": "a5731dbb-f9fb-41d2-9d99-7576c302c59d",
  "runId": "phase-0-discovery-20261218T185557Z",
  "phaseId": "phase-2a-chat-completions-parity",
  "sourceRevision": 765,
  "phaseDirectory": ".kbd-orchestrator/phases/phase-2a-chat-completions-parity",
  "contract": {
    "path": ".kbd-orchestrator/phases/phase-2a-chat-completions-parity/adopted-contract.json",
    "observation": "observed",
    "sha256": "8c05ffe1bc4c927d1c3b660e4f93a747dd89d27256baabb980ced244dda455cb",
    "contractDigest": "663e71da8247084081e24427a96473f3845d82d4b00e3065730a69aee442bc5b",
    "binding": {
      "contractPath": ".kbd-orchestrator/phases/phase-2a-chat-completions-parity/contract-implementation-candidate.json",
      "contractDigest": "663e71da8247084081e24427a96473f3845d82d4b00e3065730a69aee442bc5b",
      "scenarioDigests": {
        "AGENT-1": "94ec77a9c290f3d28bf73e3d11d23b8b52bdcc1b255ff382061239556fc78dd8",
        "HOST-1": "2441d959bad0aae1d6e9351fe61f96174e40292776deeec973a58e1f963fab38",
        "LIMIT-1": "04054fda04c969bcf78e87996eb98f1da5314ec9f2e6906d22a9402a55fe2a92",
        "MEDIA-1": "a3bc4f2be97ed623c2eb81db3e06e82bd62094486758709812a80ea05961361e",
        "SCHEMA-1": "5d9cee3dd2658c673832e06a81dd6b7176d098ff321e9d0317030b82fadc2669",
        "THINK-1": "52c4c8e77855bd14e54b47923950073975f5fb2ca54b82bb6828e30602cf8f37",
        "TOOL-1": "c935f07d9b75eec48879e19a3cd359d36326174118727cb30714162eafdd6184",
        "WIRE-1": "1d41970e5f16740f4a234b3077ab7fc76cdca2ae8d70e08880bfaa73a00d3984"
      },
      "planRevision": 1,
      "adoptionDecisionId": "contract-adoption-phase-2a-chat-completions-parity-663e71da",
      "bindingRevision": 3,
      "authority": {
        "manifestRaw": "{\"action\":\"amend-contract\",\"approver\":\"travis@tribehealthsolutions.com\",\"contractPath\":\".kbd-orchestrator/phases/phase-2a-chat-completions-parity/contract-implementation-candidate.json\",\"kind\":\"kbd.scope-authority\",\"namespace\":\"prometheus-kbd-scope-amendment\",\"newContractDigest\":\"663e71da8247084081e24427a96473f3845d82d4b00e3065730a69aee442bc5b\",\"nonce\":\"f1a9da68138dd78e43dd28c28d3bac08\",\"phaseId\":\"phase-2a-chat-completions-parity\",\"previousContractDigest\":\"474b8271a5223365cd0b8624fe1e129f1c5f59812dd6971ab42ccc2dba4f82fe\",\"projectId\":\"a5731dbb-f9fb-41d2-9d99-7576c302c59d\",\"reason\":\"Record implementation of all 24 Phase 2a source tasks. Scenarios, controls, budgets, packet and routing are unchanged. Host prerequisites remain outstanding. B4 requires separate approval. Behavior acceptance, release eligibility and release authorization remain false.\",\"runId\":\"phase-0-discovery-20261218T185557Z\",\"scenarioChanges\":{\"added\":[],\"modified\":[],\"removed\":[]},\"schemaVersion\":\"1\",\"timestamp\":\"2026-12-22T03:18:57Z\"}",
        "manifestSha256": "0e809931b00956684a10637a1ba3d29f25e9f865d752b95e7b5d7f712db032f6",
        "signature": "-----BEGIN SSH SIGNATURE-----\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgsgqOvzJMpDfEY0CKRyfxixLl97\nUxT+bg/r6Jl4BBHFcAAAAecHJvbWV0aGV1cy1rYmQtc2NvcGUtYW1lbmRtZW50AAAAAAAA\nAAZzaGE1MTIAAABTAAAAC3NzaC1lZDI1NTE5AAAAQLJuR0iDjmNKnQe7bqTN9RFwhlz10u\nA2Ag5bRJrC4HgXeIaYa427L5X5PEz5A3rii6NY9ZtT76VQS2ATD5RyVgQ=\n-----END SSH SIGNATURE-----\n",
        "approver": "travis@tribehealthsolutions.com",
        "namespace": "prometheus-kbd-scope-amendment",
        "allowedSignersSha256": "4c32adefb70e281e6c78f3ecb562088ef82209c54a9a01b1ed630ba3ed78a573"
      }
    },
    "identity": {
      "projectId": "a5731dbb-f9fb-41d2-9d99-7576c302c59d",
      "runId": "phase-0-discovery-20261218T185557Z",
      "phaseId": "phase-2a-chat-completions-parity",
      "planRevision": 1,
      "contractDigest": "663e71da8247084081e24427a96473f3845d82d4b00e3065730a69aee442bc5b"
    }
  },
  "selectedMethod": "VLBV",
  "methodSource": "project-pin",
  "deviation": null,
  "methodDecision": null,
  "retiredMethods": [],
  "references": [],
  "includedValue": [
    "Receive a weather answer grounded in both local results with recorded usage",
    "Execute the intended function with the right typed arguments and return its result to the right call",
    "Consume validated structured answers under four concurrent requests",
    "Display visible answers without confusing them with reasoning or tool arguments",
    "Read correct token accounting and distinguish success from a failed stream",
    "Recover distinct visual and textual facts in page order without exposing files or network access",
    "Keep the service available through large inputs, stalled peers and cancellation",
    "Change between Managed and Attach while preserving tool identity, accounting and ownership"
  ],
  "exclusions": [
    "Python execution or capture and generalized upstream equivalence",
    "Unreviewed model variants, Office documents, OCR, PDFium fallback and arbitrary network retrieval",
    "Phase 2b routes, tailnet serving, UI, release, deployment, Phase 8 and speed claims"
  ],
  "stage": "execute",
  "stageAuthority": {
    "operations": [
      "author agreed production without generated-code verification"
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
    "freshness": "Bind case receipts to the source, build, runtime, fixture, configuration, observer and assertion identities. A shared input change invalidates every dependent case. Do not refresh unrelated evidence without authority. Uncertain dependencies mean stale until reconciled.",
    "paths": [
      ".kbd-orchestrator/phases/phase-2a-chat-completions-parity/boundary-results.json",
      "docs/discovery/evidence/phase-2a-chat-completions-parity with immutable run and command directories"
    ]
  },
  "budgets": {
    "adopted": {
      "timeMinutes": 2880,
      "toolCalls": 1500,
      "firstRunFailures": 1,
      "repairAttempts": 3,
      "noProgressLimit": 2,
      "tokenBudget": "UNKNOWN",
      "tokenFallback": "Use the tool call ceiling. Record elapsed time and tool calls cumulatively from the first implementation task, including workers, resumed work and repairs. Reassess remaining budget at each change handoff. Preserve all prior consumption and unresolved effects.",
      "exhaustion": "Owner-approved ceilings for the prospective phase. No authority to execute. Stop at first unexpected result. On exhaustion checkpoint BLOCKED with pending effects. No automatic retry, reset, silent scope change or extension."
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
      },
      "phase:phase-1-rust-server::p1-review-remediation": {
        "key": "phase:phase-1-rust-server::p1-review-remediation",
        "receiptId": "420978112ff20577f7505c6fe71b68a3639be65a6f51585e68089987a7115aa0",
        "boundary": "phase",
        "subject": "phase-1-rust-server::p1-review-remediation",
        "sourceRevision": 313,
        "exactSignal": "Starting phase 1 out of 1: p1-review-remediation"
      },
      "phase:phase-2a-chat-completions-parity": {
        "key": "phase:phase-2a-chat-completions-parity",
        "receiptId": "acb69406c4a5702b32d53f8207ed7731323b647f3876f9a2be45c286a16b1f8e",
        "boundary": "phase",
        "subject": "phase-2a-chat-completions-parity",
        "sourceRevision": 587,
        "exactSignal": "Starting phase 3 out of 3: Chat Completions parity"
      }
    },
    "blockers": [
      {
        "id": "p2a-b4-host-observation",
        "summary": "Independent host observation capability remains unconfirmed for SCHEMA-1, MEDIA-1 and HOST-1. The repository supplies the receipt consumers, not a privileged OS monitor. Resolve host prerequisites and measurement coverage before B4 without launching a partial packet.",
        "resolved": false,
        "resolution": null,
        "fingerprint": "phase-2a-chat-completions-parity:independent-host-observations",
        "class": "measurement",
        "evidenceRef": "docs/verification/phase-2a.md"
      },
      {
        "id": "p2a-b4-owner-approval",
        "summary": "Binding 3 records implementation complete. Travis has explicitly stopped before B4. Require separate owner approval for a single B4 run after independent monitoring and remaining budget are reconciled. No candidate freeze or acceptance command has run.",
        "resolved": false,
        "resolution": null,
        "fingerprint": "phase-2a-chat-completions-parity:b4-owner-authorization",
        "class": "approval-wait",
        "evidenceRef": ".kbd-orchestrator/phases/phase-2a-chat-completions-parity/execution.md"
      },
      {
        "id": "p2a-monitoring-amendment",
        "summary": "Travis approved the monitoring approach and 2100 cumulative calls. Await owner signature and KBD application of the proposed amendment. Until then binding 3 and 1500 calls apply. The one isolated feasibility exercise ended at revision 764. No further exercise, implementation or B4 authority.",
        "resolved": false,
        "resolution": null,
        "fingerprint": "phase-2a-chat-completions-parity:monitoring-signature",
        "class": "approval-wait",
        "evidenceRef": ".kbd-orchestrator/phases/phase-2a-chat-completions-parity/amendments/phase-2a-monitoring-budget.json"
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
