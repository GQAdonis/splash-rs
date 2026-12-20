## Context

Engine: `vendor/splash`, submodule of `GQAdonis/splash`, branch `m1-1.8.2`, commit `4e1b206cf26bef6f6b897a04bb91c05f39651b55`. Target Mac: Apple M1 Max, 64 GB, macOS 26.7.4.

## Goals / Non-Goals

**Goals:** Record exact Hugging Face repository names and revisions for the baseline models and drafts.

**Non-Goals:** product code, any change under `vendor/splash`, work that belongs to a later phase.

## Decisions

- Candidate repositories exist on Hugging Face as of 2026-12-18 (HTTP 200 from the model API): `mlx-community/Qwen4-35B-A3B-6bit`, `mlx-community/Qwen4-35B-A3B-4bit`, `mlx-community/Qwen3.8-27B-4bit`, `incoai/Qwen4-35B-A3B-DFlash2`, `incoai/Qwen3.8-27B-DFlash2`. Existence is all that was checked.
- Upstream's README lists the 4-bit MLX file for Qwen4-35B-A3B, not the 6-bit one. Whether the pinned engine loads the 6-bit file is unverified until it is tried.
- Read licenses from each repository's model card and LICENSE file; quote the license identifier, do not paraphrase terms.

## Risks / Trade-offs

- The 6-bit file may not load. Decision 2 then falls back to 4-bit, which is Travis's call.
- Downloads are tens of GB.
