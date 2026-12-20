# Derived method context

Method: owner-reviewed-discovery (signed-decision); phase: phase-0-discovery; revision: 129; status: RESOLVED_REFERENCES.

This is a recovery index, not execution permission. Resolve current canonical decisions and contract before dependent action.

```json
{
  "schemaVersion": 1,
  "kind": "kbd.derived-method-context",
  "generatedAt": "2026-12-19T20:54:20.113Z",
  "authority": "derived-read-only-index; canonical signed decisions, phase binding, contract and governing host policy remain authority",
  "projectId": "a5731dbb-f9fb-41d2-9d99-7576c302c59d",
  "runId": "phase-0-discovery-20261218T185557Z",
  "phaseId": "phase-0-discovery",
  "sourceRevision": 129,
  "phaseDirectory": ".kbd-orchestrator/phases/phase-0-discovery",
  "contract": {
    "path": ".kbd-orchestrator/phases/phase-0-discovery/adopted-contract.json",
    "observation": "observed",
    "sha256": "b3afebf41c0e766eca70af778e69c24bbff30926e3f45ae7b35d8877eee16118",
    "contractDigest": "7b2194da91e4cb76b1e99647652afc3317e8a42403e38b0cfaf6f15a2ca649cf",
    "binding": {
      "contractPath": ".kbd-orchestrator/phases/phase-0-discovery/contract-amendment-candidate.json",
      "contractDigest": "7b2194da91e4cb76b1e99647652afc3317e8a42403e38b0cfaf6f15a2ca649cf",
      "scenarioDigests": {
        "SCN-ENGINE-1": "444204d2ca86ee9aae61221a3cf5b0a1a200d99eaca2e815b4319cd0d6060271",
        "SCN-MODEL-1": "c0666eab9db740bab0ca3e8bbb0675ecc922e9c67d697fb6410a6251d9020d31"
      },
      "planRevision": 1,
      "adoptionDecisionId": "contract-adoption-phase-0-discovery-7b2194da",
      "bindingRevision": 2,
      "amendedScenarios": [
        "SCN-MODEL-1"
      ],
      "authority": {
        "manifestRaw": "{\"action\":\"amend-contract\",\"approver\":\"travis@tribehealthsolutions.com\",\"contractPath\":\".kbd-orchestrator/phases/phase-0-discovery/contract-amendment-candidate.json\",\"kind\":\"kbd.scope-authority\",\"namespace\":\"prometheus-kbd-scope-amendment\",\"newContractDigest\":\"7b2194da91e4cb76b1e99647652afc3317e8a42403e38b0cfaf6f15a2ca649cf\",\"nonce\":\"123a20a08192c064224b09f8b789c12c\",\"phaseId\":\"phase-0-discovery\",\"previousContractDigest\":\"86e3c1d9e2ebde4ae949c1dc1158269c5bf41d16c88042db75c1f6e8c94c837d\",\"projectId\":\"a5731dbb-f9fb-41d2-9d99-7576c302c59d\",\"reason\":\"Owner decision 2026-12-19: native reference only; the upstream Python server is not run\",\"runId\":\"phase-0-discovery-20261218T185557Z\",\"scenarioChanges\":{\"added\":[],\"modified\":[\"SCN-MODEL-1\"],\"removed\":[]},\"schemaVersion\":\"1\",\"timestamp\":\"2026-12-19T17:09:34Z\"}",
        "manifestSha256": "398d9a8ce751ba132622beb2ff318b1bce7aba0fccc2e129d0931792bbe49201",
        "signature": "-----BEGIN SSH SIGNATURE-----\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgsgqOvzJMpDfEY0CKRyfxixLl97\nUxT+bg/r6Jl4BBHFcAAAAecHJvbWV0aGV1cy1rYmQtc2NvcGUtYW1lbmRtZW50AAAAAAAA\nAAZzaGE1MTIAAABTAAAAC3NzaC1lZDI1NTE5AAAAQCDxV/2QsnK/biYoF1rT8OV4dtpix0\n0QPVIFgIgZ16Sp4tddrEPijbqY7qpUXn5ekYLDMCwIquQmHyUxL1Vsyg0=\n-----END SSH SIGNATURE-----\n",
        "approver": "travis@tribehealthsolutions.com",
        "namespace": "prometheus-kbd-scope-amendment",
        "allowedSignersSha256": "4c32adefb70e281e6c78f3ecb562088ef82209c54a9a01b1ed630ba3ed78a573"
      }
    },
    "identity": {
      "projectId": "a5731dbb-f9fb-41d2-9d99-7576c302c59d",
      "runId": "phase-0-discovery-20261218T185557Z",
      "phaseId": "phase-0-discovery",
      "planRevision": 1,
      "contractDigest": "7b2194da91e4cb76b1e99647652afc3317e8a42403e38b0cfaf6f15a2ca649cf"
    }
  },
  "selectedMethod": "owner-reviewed-discovery",
  "methodSource": "signed-decision",
  "deviation": {
    "method": "owner-reviewed-discovery",
    "decisionId": "KBD-METHOD-phase-0-discovery-7b2194da",
    "cadence": "No generated code exists in this phase. The unmodified vendored engine and upstream tools may be run during the phase, serialized on the one GPU. Model downloads and long benchmark runs need operator approval first. The upstream Python server is not run (KBD-SCOPE-phase-0-discovery-native-reference-only).",
    "reason": "Phase 0 delivers documents and measurements of an unmodified engine, and discovery needs repeated runs. Selected by Travis James on 2026-12-18 (Option B); re-recorded against the amended contract 7b2194da, which he had signed on 2026-12-19."
  },
  "methodDecision": {
    "id": "KBD-METHOD-phase-0-discovery-7b2194da",
    "summary": "KBD-METHOD {\"phaseId\":\"phase-0-discovery\",\"contractDigest\":\"7b2194da91e4cb76b1e99647652afc3317e8a42403e38b0cfaf6f15a2ca649cf\",\"method\":\"owner-reviewed-discovery\",\"cadence\":\"No generated code exists in this phase. The unmodified vendored engine and upstream tools may be run during the phase, serialized on the one GPU. Model downloads and long benchmark runs need operator approval first. The upstream Python server is not run (KBD-SCOPE-phase-0-discovery-native-reference-only).\",\"reason\":\"Phase 0 delivers documents and measurements of an unmodified engine, and discovery needs repeated runs. Selected by Travis James on 2026-12-18 (Option B); re-recorded against the amended contract 7b2194da, which he had signed on 2026-12-19.\",\"retiredMethods\":[],\"references\":[{\"path\":\".kbd-orchestrator/phases/phase-0-discovery/plan.md\",\"sha256\":\"270772318201cca2ad0b3ddc144cfaaa31413429380dcac19f23cba6317e9e8a\"}]}",
    "planRevision": 1,
    "supersedes": "KBD-METHOD-phase-0-discovery-86e3c1d9"
  },
  "retiredMethods": [],
  "references": [
    {
      "path": ".kbd-orchestrator/phases/phase-0-discovery/plan.md",
      "observation": "observed",
      "sha256": "270772318201cca2ad0b3ddc144cfaaa31413429380dcac19f23cba6317e9e8a",
      "expectedSha256": "270772318201cca2ad0b3ddc144cfaaa31413429380dcac19f23cba6317e9e8a",
      "matches": true
    }
  ],
  "includedValue": [
    "The pinned M1 engine builds and passes its Metal kernel tests on the target Mac",
    "The engine runs the baseline model on the target Mac, shown by upstream's native runtime oracle",
    {
      "item": "Four discovery documents and the toolchain record",
      "nonObservable": true,
      "reason": "Accepted by review against the OpenSpec requirements; no command judges them"
    }
  ],
  "exclusions": [
    "Product code",
    "Any change under vendor/splash",
    "Speed thresholds",
    "The 6-bit model as a required scenario",
    "Comparison with other engines"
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
    "freshness": "Per-scenario invalidationKeys; a new engine commit invalidates both scenarios.",
    "paths": [
      "boundary-results.json",
      "docs/discovery/evidence"
    ]
  },
  "budgets": {
    "adopted": {
      "timeMinutes": 480,
      "toolCalls": 150,
      "repairAttempts": 1,
      "noProgressLimit": 2,
      "firstRunFailures": 1,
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
