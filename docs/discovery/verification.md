# Phase 0 verification record

The remaining sections of this file are added by the OpenSpec change `p0-verification-and-d8`.

## Model files

OpenSpec change `p0-model-files`, tasks 1.1 and 1.2. Status: **implemented** (document written; not yet reviewed). No model weights were downloaded. Nothing was built or run.

### How to read this section

Each fact carries one of three marks.

- **looked up**: taken from the public Hugging Face API or a raw repository file on 2026-12-19, with the URL. No token was sent.
- **read**: read in the pinned Splash source, `vendor/splash` at commit `4e1b206cf26bef6f6b897a04bb91c05f39651b55` (`git -C vendor/splash rev-parse HEAD`), with file and line.
- **unverified**: not confirmed by either. The reason is given.

Revisions are the commit SHA of each repository's default branch (`sha` in the API answer) at the time of the lookup. A later push moves the branch. Task 1.3 must download by these SHAs, or record the new ones.

Lookups ran between 2026-12-19T14:46Z and 14:49Z. Every request below returned HTTP 200 unless a status is stated.

### Repositories and revisions

Sizes are the sum of the `size` fields of the `*.safetensors` files in the `siblings` list returned with `?blobs=true`. GB is 10^9 bytes.

| | `mlx-community/Qwen4-35B-A3B-6bit` | `mlx-community/Qwen4-35B-A3B-4bit` | `mlx-community/Qwen3.8-27B-4bit` |
|---|---|---|---|
| Role in Phase 0 | Baseline (Decision 2) | Measured beside the baseline (Decision 2) | Second model |
| Revision (main) | `019909c5435af1b764de1d342cfd710d1e90fbcb` | `8f55c0174eea7d6ee46ccaefdc1b59b219800209` | `b935172e4bb5dcd0543774a34748fb92422e3027` |
| Last modified | 2026-12-04T02:10:17Z | 2026-12-04T02:10:02Z | 2026-11-11T08:42:04Z |
| Gated | `false` | `false` | `false` |
| License, model card front matter | `license: apache-2.0` | `license: apache-2.0` | `license: apache-2.0` |
| `LICENSE` file | None. `/raw/main/LICENSE` returned 404 | None. 404 | None. 404 |
| Base model named | `base_model: Qwen/Qwen4-35B-A3B` | `base_model: Qwen/Qwen4-35B-A3B` | `base_model: Qwen/Qwen3.8-27B` |
| Weight files | 9 shards, 46,028,786,415 bytes (46.03 GB) | 7 shards, 32,154,957,785 bytes (32.15 GB) | 3 shards, 16,054,541,349 bytes (16.05 GB) |
| `config.json` `quantization` | `{"group_size": 64, "bits": 6, "mode": "affine"}` | `{"group_size": 64, "bits": 4, "mode": "affine"}` | `{"group_size": 64, "bits": 4, "mode": "affine"}` |
| `config.json` model type | `qwen4_moe`, text `qwen4_moe_text` | `qwen4_moe`, text `qwen4_moe_text` | `qwen3_5`, text `qwen3_5_text` |
| Mark | **looked up** | **looked up** | **looked up** |

| | `incoai/Qwen4-35B-A3B-DFlash2` | `incoai/Qwen3.8-27B-DFlash2` |
|---|---|---|
| Role in Phase 0 | Draft for Qwen4-35B-A3B | Draft for Qwen3.8-27B |
| Revision (main) | `c5a9152602aa9af9165e518f1df3aa09688217fe` | `015e795645c74b1a0eeef3b570031fb62e769bc5` |
| Last modified | 2026-12-08T09:58:30Z | 2026-09-17T22:40:34Z |
| Gated | `false` | `false` |
| License, model card front matter | `license: apache-2.0` | `license: apache-2.0` |
| License, model card body | "This model is released under the [Apache License 2.0](LICENSE)." | No license section in the card body |
| `LICENSE` file | Present, 11,338 bytes. Apache License, Version 2.0. Copyright line: "Copyright 2026 RadixArk" | None. `/raw/main/LICENSE` returned 404 |
| Base model named | `base_model: RadixArk/Qwen4-35B-A3B-Dflash2`, `base_model_relation: finetune`. Card body names the target `Qwen/Qwen4-35B-A3B` | `base_model: Qwen/Qwen3.8-27B` |
| Weight files | `model.safetensors`, 790,326,328 bytes (0.79 GB) | `model.safetensors`, 3,848,817,896 bytes (3.85 GB) |
| `config.json` | `architectures: ["DFlash2DraftModel"]`, `dtype: bfloat16` | `architectures: ["DFlash2DraftModel"]`, `dtype: bfloat16` |
| Mark | **looked up** | **looked up** |

Download totals for task 1.3, from the sizes above (arithmetic, not a lookup): 6-bit with its draft 46.82 GB; 4-bit with its draft 32.95 GB; 27B with its draft 19.90 GB; all five repositories 98.88 GB of weight files. Tokenizer and configuration files add about 24 MB per target.

Lookup URLs, all fetched 2026-12-19:

- `https://huggingface.co/api/models/<repo>?blobs=true` for each of the five repositories (`sha`, `lastModified`, `gated`, `cardData`, `siblings`).
- `https://huggingface.co/<repo>/raw/main/README.md` for each of the five.
- `https://huggingface.co/<repo>/raw/main/LICENSE` for each of the five. 200 for `incoai/Qwen4-35B-A3B-DFlash2`; 404 for the other four.
- `https://huggingface.co/<repo>/raw/main/config.json` for each of the five.
- `https://huggingface.co/api/models/Qwen/Qwen4-35B-A3B`, `.../Qwen/Qwen3.8-27B` and `.../RadixArk/Qwen4-35B-A3B-Dflash2` for the base models' stated licenses (below).

### Licenses of the models these are derived from

The conversions and drafts name other repositories as their base. Their stated licenses, from `cardData.license` in the API answer:

| Repository | Revision (main) | Stated license | Gated | Mark |
|---|---|---|---|---|
| `Qwen/Qwen4-35B-A3B` | `c93e56b88723044caa5fb44d752795e41f7a0cc8` | `apache-2.0` | `false` | **looked up** |
| `Qwen/Qwen3.8-27B` | `37561816e66b5b9153b1b64c10968c18c1e6f4a0` | `apache-2.0` | `false` | **looked up** |
| `RadixArk/Qwen4-35B-A3B-Dflash2` | `162f0a55c9d0649a91eaf7d4514df15f6c5c95c8` | `apache-2.0`; names `base_model: Qwen/Qwen4-35B-A3B` | `false` | **looked up** |

Only the license identifier was read for these three. Their README and LICENSE files were not fetched. **unverified**: whether any of them carries a NOTICE file or extra terms in the card body.

`Qwen/Qwen4-35B-A3B` at `c93e56b8...` is the same commit the pinned source names for the Qwen4 tokenizer release (`install/families.py:90-92`). **read**

### License terms and redistribution

This is not legal advice. It records what each repository states.

The only license text found in the five repositories is the `LICENSE` file of `incoai/Qwen4-35B-A3B-DFlash2`. It differs from `vendor/splash/LICENSE` in one line, the copyright line of the appendix ("Copyright 2026 RadixArk" against the unfilled template line), and in a missing final newline. **looked up** and **read** (`diff` of the fetched file against `vendor/splash/LICENSE`).

Its redistribution terms, quoted from that file:

> 2. Grant of Copyright License. Subject to the terms and conditions of this License, each Contributor hereby grants to You a perpetual, worldwide, non-exclusive, no-charge, royalty-free, irrevocable copyright license to reproduce, prepare Derivative Works of, publicly display, publicly perform, sublicense, and distribute the Work and such Derivative Works in Source or Object form.

> 4. Redistribution. You may reproduce and distribute copies of the Work or Derivative Works thereof in any medium, with or without modifications, and in Source or Object form, provided that You meet the following conditions:
>
> (a) You must give any other recipients of the Work or Derivative Works a copy of this License; and
>
> (b) You must cause any modified files to carry prominent notices stating that You changed the files; and
>
> (c) You must retain, in the Source form of any Derivative Works that You distribute, all copyright, patent, trademark, and attribution notices from the Source form of the Work, excluding those notices that do not pertain to any part of the Derivative Works; and
>
> (d) If the Work includes a "NOTICE" text file as part of its distribution, then any Derivative Works that You distribute must include a readable copy of the attribution notices contained within such NOTICE file [...]

Condition (d) is cut short here; the full text is in the file at the revision above.

Findings for the two drafts:

| Draft | Stated license | Does the stated license permit redistribution inside another application? | Mark |
|---|---|---|---|
| `incoai/Qwen4-35B-A3B-DFlash2` | `apache-2.0` in the card front matter, in the card body and as a `LICENSE` file | Yes, under the conditions of section 4 quoted above. The repository has no `NOTICE` file in its file list, so condition (d) has nothing to carry. The copyright line names RadixArk, not Inco; the card says the model is fine-tuned from RadixArk's draft. A redistributed copy keeps that line. | **looked up** |
| `incoai/Qwen3.8-27B-DFlash2` | `apache-2.0` in the card front matter only | The identifier names a license that permits it under the same section 4. The repository ships no license text and no copyright notice, and the card body has no license section. The statement is a single metadata field. Redistribution is recorded as permitted on the stated identifier, with the license text itself **unverified** for this repository because there is none to read. A redistributor would have to supply the license copy that condition (a) requires. | **looked up** (identifier); **unverified** (license text, copyright holder) |

Findings for the three targets: each states `license: apache-2.0` in the card front matter and ships no `LICENSE` file. Each points to the original Qwen model card for details. **looked up**. The Qwen base repositories state `apache-2.0` (table above); their license files were not fetched. **unverified**: the copyright notices a redistributed copy of a target would have to carry.

Two limits on what this establishes:

- A Hugging Face `license` field is the uploader's statement. Nothing here checks that the uploader holds the rights. **unverified**
- The pinned Splash source does not redistribute drafts. It downloads them from the Hub by repository name (`docs/models.md:923-931`; `install/components.py:116-124`). **read**. If RustySplash does the same, it redistributes nothing and section 4 is not engaged for the weights. Bundling weights inside a release artifact is the case section 4 governs. Which of the two RustySplash does is not decided in this change.

### What the pinned source names and pairs

All **read** at commit `4e1b206c`.

Which of the five repositories the source names:

| Repository | Named in the pinned source? | Where |
|---|---|---|
| `mlx-community/Qwen4-35B-A3B-6bit` | **No.** `git grep -i -E "Qwen4-35B-A3B-6bit|-6bit" 4e1b206c` over the whole tree returns nothing | none |
| `mlx-community/Qwen4-35B-A3B-4bit` | Yes | `README.md:95` (Models table); `install/suggested-models.tsv:10`; `docs/models.md:198` |
| `mlx-community/Qwen3.8-27B-4bit` | Yes | `README.md:96`; `install/suggested-models.tsv:15`; `install/models.py:58`; `docs/models.md:103` |
| `incoai/Qwen4-35B-A3B-DFlash2` | Yes | `install/families.py:185-193`; `docs/models.md:43` |
| `incoai/Qwen3.8-27B-DFlash2` | Yes | `install/families.py:163`; `docs/models.md:1796` |

The only MLX Qwen4-35B-A3B repositories the tree names are `mlx-community/Qwen4-35B-A3B-4bit` (nine places) and `mlx-community/Qwen4-35B-A3B-oQ4e-mtp` (once, `install/families.py:88`, as a tokenizer example). **read**

How drafts are paired:

- The pairing is by family, in the tuple `FAMILIES` of `install/families.py:162-208`. Family `Qwen3.8-27B` has draft `incoai/Qwen3.8-27B-DFlash2` (line 163). Family `Qwen4-35B-A3B` has draft `incoai/Qwen4-35B-A3B-DFlash2` with `former_drafts=("RadixArk/Qwen4-35B-A3B-Dflash2",)` (lines 185-193). **read**
- A target's family is decided from its configuration, not its repository name. `install/families.py:4-6`: "A target's family is the one the engine finds its configuration to describe [...] never its repository's name." `docs/models.md:42-44`: "repository names and model-card `base_model` fields play no part." **read**
- So the 6-bit and the 4-bit Qwen4 files, if both are accepted as family `Qwen4-35B-A3B`, get the same draft. That the engine classes the 6-bit file as that family is **unverified** until its `model-check` is run on it. Its `config.json` declares text model type `qwen4_moe_text` (**looked up**), which `docs/models.md:49` lists for the Qwen4 architecture (**read**).
- A draft follows its repository's default branch unless `--draft-revision` names a branch, tag or commit; `--draft-model` takes another repository or a local directory (`docs/models.md:927-931`; `install/models.py:443-451`). **read**
- With local files (`--model-dir`) nothing is downloaded. The family's draft must already be in the Hub cache, or `--draft-model` must name a local directory. For Qwen4-35B-A3B a cached copy of the former RadixArk draft stands in when the cache lacks the incoai one (`docs/models.md:1739-1747`, `935-941`). **read**. Consequence for the baseline: if the RadixArk draft is in the cache and the incoai draft is not, a run can silently use a different draft than the one recorded here. Task 1.3 and the baseline must record which draft directory was loaded.
- A draft is accepted only if `config.json` has `architectures == ["DFlash2DraftModel"]` and every tensor is BF16 (`install/components.py:116-120`, `137-141`). Both draft repositories declare that architecture and `dtype: bfloat16` in `config.json` (**looked up**). Tensor dtypes inside the weight files are **unverified**; the files were not downloaded.

Does the source mention a 6-bit Qwen4-35B-A3B MLX file at all:

- By name, no (table above). The README Models table and `install/suggested-models.tsv` list the 4-bit MLX file only, and the TSV header says "README.md's Models table must list only these IDs" (`install/suggested-models.tsv:7-8`). **read**
- By format, the source says the engine loads it. `docs/models.md:135-137`: "The engine loads affine 2, 3, 4, 5, 6 or 8 bits in groups of 32, 64 or 128 [...] and refuses any other format, naming the module." The format table has `af6g64` (`runtime/metal/abi/QuantFormat.h:244`). The 6-bit repository declares affine, 6 bits, group size 64 (**looked up**). **read**
- A code comment reports a timing for a 35B expert layer "on a 32-core M1 Max [...] in AF6G64" (`runtime/metal/abi/MoE.h:108-109`). That is the fork author's note about one kernel, not a statement that the whole 6-bit model loads or serves on an M1 Max. **read**
- Whether `mlx-community/Qwen4-35B-A3B-6bit` passes `model-check`, loads, and decodes on the target Mac with the pinned engine is **unverified**. Nothing was run.

Other statements in the source that bear on the model choice, all **read**:

- The fork's own M1 Max decode figures are for "27B MLX 4-bit" (`README.md:12`). The tree gives no M1 or M2 figure for any Qwen4-35B-A3B file.
- Upstream recommends the GGUF over the MLX conversion for Qwen4-35B-A3B: "For long reasoning on Qwen4-35B-A3B we recommend its GGUF" and reports that `mlx-community/Qwen4-35B-A3B-4bit` "ran out of tokens with its thinking open 72 times against the GGUF's 49 and fell into verbatim thinking loops 7 times against none" (`docs/models.md:193-203`). The statement is about the 4-bit file. The source says nothing about the 6-bit file's behaviour.
- `install/suggested-models.tsv:10` gives the 4-bit Qwen4 MLX file a download of 33 GB including its draft, for Macs of 24 GB and up. That matches the 32.95 GB computed above.
- The fork README says the branch "ports Splash 1.8.1" (`README.md:7`); the branch is named `m1-1.8.2` and `docs/release-notes/1.8.2.md` exists. Which release the pinned commit corresponds to is for the engine-build change to settle.

### The finding that is most uncomfortable for the plan

Decision 2 makes `Qwen4-35B-A3B`, MLX 6-bit, the Phase 0 baseline. The pinned engine source never names that file. Everything the source lists, suggests, benchmarks on M1, or discusses for Qwen4 in MLX form is the 4-bit file, and for long reasoning upstream recommends the GGUF over MLX altogether.

The 6-bit file is 46.03 GB of weights before the draft (0.79 GB), the vision tower's working memory, and any KV cache. The target Mac has 64 GB. The model card reports "Peak memory was about 47 GB in a short image test on an M3 Ultra", under mlx-lm, not Splash (**looked up**). KV memory per token on the pinned engine is not known, so whether the 6-bit file leaves room for the 128K context cap of Decision 5, or for 4 or 8 concurrent requests, is **unverified**. If it does not, the baseline falls back to 4-bit, which is the file upstream itself reports looping on long reasoning.

The source's stated format support (affine 6-bit, group 64) is the one piece of evidence that the 6-bit file should load. It is a sentence in a document, not a run.

### Disagreements with `docs/splash-rs-architecture-spec-plan.md`

- Plan lines 599 and 651 use `unsloth/Qwen4-35B-A3B-GGUF:UD-Q6_K_XL` as the example model. That variant is not named anywhere in the pinned source (`git grep "Q6_K_XL" 4e1b206c` returns nothing). The source's Qwen4 GGUF example is `unsloth/Qwen4-35B-A3B-GGUF:UD-Q4_K_M` (`README.md:95`). Whether the `UD-Q6_K_XL` variant exists on Hugging Face was not looked up. **unverified**
- Section 11 item 2 (plan line 1071) and Decision 2 name MLX 6-bit as the baseline. The pinned source lists only MLX 4-bit for Qwen4-35B-A3B. This is not a contradiction of the engine's stated capability (above), but the plan rests on a file the source does not list.
- Plan line 1058 gives "about 318 [tokens per second] at 6-bit using 47 GB" for Splash on an M5 Ultra. The only 47 GB figure found today is the model card's mlx-lm peak on an M3 Ultra. The plan's source for its figure was not checked here. **unverified**
- Plan risk R9 (line 1048) asks whether draft licenses "restrict serving to others". Both drafts state `apache-2.0`. Nothing found restricts serving. The open point is narrower: `incoai/Qwen3.8-27B-DFlash2` ships no license text.

### Open items

| Item | Why it is open | Owner |
|---|---|---|
| The 6-bit file loads and serves on the target Mac | Nothing was run. Needs task 1.3 and the engine build | Phase 0 baseline |
| Memory headroom of the 6-bit file on 64 GB at 128K context and at 2, 4, 8 concurrent requests | KV memory per token is not known | Phase 0 baseline |
| License text and copyright holder for `incoai/Qwen3.8-27B-DFlash2` | Repository has no `LICENSE` file | Travis: accept the metadata field, or ask Inco to add the file |
| Copyright notices for the three MLX targets | No `LICENSE` file in any of them; base repositories' license files not fetched | Before any bundling of weights |
| Whether RustySplash bundles weights or downloads them | Decides whether redistribution terms apply at all | Travis, through the product-manager |
| Draft tensor dtypes are all BF16 | Weight files not downloaded | Task 1.3 |
| Revisions still current at download time | Default branches can move | Task 1.3 |

## Verification items and differences from the plan

OpenSpec change `p0-verification-and-d8`, tasks 1.1 and 1.2. Status: **implemented** (document written; not reviewed). Written 2026-12-19. Nothing was built or run to write it. No Python was run.

Owner decision, 2026-12-19: Phase 0 takes a native reference only. The upstream Python server is never run. Anything that could only be checked through that server is recorded as unverified and deferred to the Rust service in Phase 1.

### Marks used here

- **read**: read in the pinned source, `vendor/splash` at `4e1b206cf26bef6f6b897a04bb91c05f39651b55`, or in an existing discovery document that cites that source. File and line follow. A read claim says what the code or its documents say. It does not say an engine was observed doing it.
- **measured**: observed today, with the evidence path.
- **unverified**: not confirmed. The one check that would settle it and the phase that runs it are named.

### The [V] items

`grep -n '\[V\]' docs/splash-rs-architecture-spec-plan.md` returns 11 lines. Line 51 is the legend and line 730 is the Phase 0 task. Nine lines carry an item. The change proposal says 11 items; the plan has 9. **read**

| # | Plan line | Item | Answer | Mark |
|---|---|---|---|---|
| 1 | 86 | Transport and frame format between server and engine | Child process on stdin and stdout pipes, no socket. 16-byte header (magic `SPLH`, u16 version, u16 type, u64 length), little-endian, protocol version 20, status schema 8, no negotiation. Full record in `docs/discovery/engine-protocol.md` sections 1 to 5 | **read** [`runtime/main.mm` L331; `runtime/engine/Protocol.hpp` L21-25; `server/runtime.py` L716-729] |
| 2 | 120 | Where tokenization, sampling and image preprocessing live | Tokenization and detokenization: Python (`server/tokenization.py` `PromptTokenizer.encode` L278; `server/backend.py` `CallbackStreamer` L259). The engine has no tokenizer and exchanges token ids. Sampling: engine (`runtime/ops/Sampling.hpp`, `runtime/metal/kernels/decode/sampling.metal`); Python validates, fills defaults and draws the seed. Images: Python resizes to uint8 RGB; the engine normalizes and encodes. Grammar masks: Python, in answer to engine MaskRequest events. Full record in `docs/discovery/python-inventory.md` section 3 | **read**. The absence of a tokenizer in the engine is by search of `runtime/`, not by reading every file |
| 3 | 172 | Is the engine loaded in-process by Python (would flip D2)? | No. The server starts it with `subprocess.Popen` and three pipes. A search of `server/`, `install/`, `splash` and `runtime/` for `ctypes`, `cffi`, `CDLL`, `dlopen`, `pybind` and `PyInit_` finds three users, none of them the engine: `server/document_worker.py` L98 (`libproc`), `install/hub.py` L1110 (CoreFoundation), `install/delta.py` L297 (libc `clonefile`). D2 stands. This closes open item 16 of `engine-protocol.md` section 13 by search instead of by running the server | **read** [`server/runtime.py` L716-729; `git grep` over the four trees at the pin] |
| 4 | 394 | Peer-identity lookup against the Headscale fork; which Tailscale client variant on the Mac | Not tried. Nothing in `vendor/splash` bears on it | **unverified**. Check: on a Mac joined to the Headscale tailnet, ask the local Tailscale daemon who owns a connecting peer address and compare with the Headscale node list; repeat with the system-daemon client variant before any user logs in. Needs Headscale access. Phase 5 (plan line 788 puts the identity lookup there) |
| 5 | 399 | Can the engine namespace the SSD cache by salt? | By key, yes. By directory or encryption, no. The first block of a salted prompt folds the 128-bit salt into its identity, "so that the chains of different salts part at the root", and "a persistent tier records it with each block". Requests share cached KV and states only with requests of the same salt. There is one cache root per engine, not one per salt. One cache is outside the salt: encoded image rows are kept "for every request, keyed by the image and not the salt" | **read** [`runtime/engine/KvCache.hpp` L35-42, L102-104; `runtime/engine/Types.hpp` L58-66; `runtime/engine/Cache.hpp` L32-37; `runtime/main.mm` L235-238; `docs/api.md` L95-100]. That a restarted engine keeps salts apart when it reads the cache back from disk is **unverified**. Check: Rust engine client, persistent cache on, same prompt under salt A, restart, same prompt under salt B, then A; read `stateSource` and `matchedPromptTokens` in Start. Phase 1 |
| 6 | 432 | "The engine already favors" a request that can resume from held state over a cold prefill, within a priority class | Not stated in that form. The scheduler's stated rule within a priority is: an overdue request leads, oldest first; otherwise "the lane of the fewest remaining rows leads". Admission also plans around requests "that restore their prefix from the SSD cache before they run". Whether remaining rows are counted after the cached prefix, which would make the plan's sentence true in effect, was not traced | **read** for the rule [`runtime/engine/Scheduler.hpp` L96-99, L126-140, L185-207]; **unverified** for the plan's claim. Check: Rust engine client, one lane, two Normal requests submitted together, one with a cached prefix and one cold; read the order of the two Start events. Phase 1 |
| 7 | 538 | Decode lanes: "upstream documents one to four per step" | One to eight. The default is four. `--max-concurrent-requests` takes 1 to 8; the build maximum is `SPLASH_MAXIMUM_BATCH_WIDTH 8u` and the default `SPLASH_DEFAULT_LANES 4u`. Ready reports the value in force. More than four lanes can cost context where memory is short | **read** [`docs/server.md` L254; `runtime/metal/abi/ExecutionGeometry.h` L42-47]. The value Ready reports for the baseline model on the M1 Max is **unverified** (`engine-protocol.md` section 13 item 12; Phase 1) |
| 8 | 553 | Can `prometheus_parking_lot` 0.3 per-kind limits express a per-tenant kind? | Not looked at. The crate is not in `vendor/splash` and no discovery document covers its API | **unverified**. Check: read the 0.3 source for how a resource kind is declared and whether kinds can be created at run time per tenant. It needs neither the engine nor Headscale. Phase 4, before `splash-sched` is designed (risk R7) |
| 9 | 555 | Token streaming beside the pool's mailbox in the 0.3 API | Not looked at, for the same reason | **unverified**. Check: read the 0.3 executor API for whether a task can hold its units while it sends on a channel of its own. Phase 4 |

Count: 5 answered by reading (items 1, 2, 3, 5, 7), 4 unverified (items 4, 6, 8, 9). Items 5 and 7 each carry one part that needs the running engine.

### Deferred to the Rust engine client in Phase 1

The 18 open items in `docs/discovery/engine-protocol.md` section 13 each need a running engine. None was run. They move to Phase 1 as written there, with two changes:

- Item 16 (no in-process load in upstream's server) is settled by search (item 3 above). Its original check needed the Python server, which is not run.
- Item 13 (cost of the process hop per token) is also gate condition 2 of Decision D8. It stays **unverified**.

Checks that only the upstream Python server could answer are not run at all. Known cases: the byte layout of `llguidance` masks as upstream sends them (item 4 there; the Rust mask producer is checked against the engine instead), and upstream's HTTP behaviour, for which no reference transcript is taken in Phase 0. **unverified**, deferred to the Rust service in Phase 1.

### Differences from the plan

The source wins. The first six rows are from `docs/discovery/engine-protocol.md` section 15 and `docs/discovery/python-inventory.md` sections 1, 5 and 8. They were not re-read line by line for this change, except the version constant.

| # | Plan says | Source or measurement says | Mark |
|---|---|---|---|
| 1 | FR-ENG-3 (line 462): restart at once on the first failure, delay on a repeat within 60 seconds, stop after a third | Restart at once on the first failure of a streak; then wait 5, 10, 20, 40, 60 seconds; stop at the sixth short-lived failure in a row. 60 seconds of serving resets the streak. Memory start failures back off without counting. Four start-failure kinds never relaunch. A failure during re-runs only relaunches at once | **read** [`server/supervision.py` L186-205; `server/backend.py` L708-741] |
| 2 | FR-ENG-2 (line 461): start request, token output, cancel, status, memory release, shutdown | The protocol also has MaskRequest and MaskResponse, PixelsRequest and ImagePixels, GpuShare, Stop, Warming, StartFailed and PromptProgress. The gateway must answer MaskRequest within 5 seconds and PixelsRequest before a request starts | **read** [`runtime/engine/Protocol.hpp` L33-54] |
| 3 | Lines 170 and 213: an engine upgrade is a binary swap | True only while the protocol version is unchanged. The version is an exact-match compiled constant on both sides; a mismatch is fatal on the first frame. Each engine pin needs a matching `splash-protocol` | **read** [`runtime/engine/Protocol.cpp` L1280-1303] |
| 4 | Hard rule: every engine request carries a server-derived tenant cache salt | The wire has one 128-bit salt field. Upstream fills it from the client's `cache_salt` string alone (BLAKE2b, 16 bytes) and sends zero when the client gives none. Upstream has no tenant. The rule is met only by the Rust side computing the field | **read** [`server/request_fields.py` L111-123; `runtime/engine/Types.hpp` L58-66] |
| 5 | Earlier discovery text and plan assumptions: protocol version 18 | Protocol version 20. It went from 18 to 20 in one upstream commit, `81c212a1` (2026-12-12), which moved image pixels out of the request | **read** [`runtime/engine/Protocol.hpp` L21; `engine-protocol.md` section 12] |
| 6 | Premise: the engine is kept unchanged and all the Python is replaced, so M1 and M2 support comes with the engine | Part of the fork's M1 and M2 support is in the Python. Four files differ from upstream 1.8.2 (301 lines added, 7 removed): `server/serve_options.py`, `server/server.py`, `server/runtime.py`, `install/families.py`. They add six Apple7/8-only engine flags and a relaunch rule that tightens the prefill bound after a macOS display-stall abort. The Rust supervisor must carry both | **read** [`git diff --stat dc47951 4e1b206 -- server install`; `python-inventory.md` section 5] |
| 7 | Phase 0 value: the pinned engine passes its Metal kernel tests on the target Mac | Upstream's `check-native-metal` fails one test on this Mac. `make` exit 2. Failure: `oQh compact images: unable to create Metal pipeline moe_trellis_pass_sm32`. 2560 lines end in `ok`. `make` stopped there, so the later targets, including `test-sanitizers-metal`, have no result. The failing format (oQh v2) is not the baseline's format. Whether the failure touches the baseline models is **unverified** | **measured** [`docs/discovery/evidence/2026-12-19-check-native-metal/README.md`, `run.log` lines 2501-2510 and 2710, `run.exit`] |
| 8 | Decision 2: the baseline is `Qwen4-35B-A3B`, MLX 6-bit | The pinned source never names that file. It names the 4-bit MLX file only. Detail in "Model files" above | **read** [`git grep -i -E "Qwen4-35B-A3B-6bit\|-6bit" 4e1b206c` returns nothing] |
| 9 | Line 538: one to four lanes | One to eight, default four (item 7 above) | **read** |
| 10 | Line 397: the tenant salt "removes cache-timing as a way to learn about someone else's prompts" | Not for images. Encoded image rows are shared across salts by design (item 5 above). Two tenants who send the same image share its encoding | **read** [`docs/api.md` L95-100, L393-396] |

Rows 9 and 10 were found while answering the [V] items today. The others were already recorded.

### The uncomfortable thing

The salt does not isolate everything. The plan's isolation rule rests on one 128-bit field, and the engine documents a cache that ignores it: encoded image rows, keyed by the image alone. A tenant who already holds an image can learn from timing whether someone else on the Mac has sent it. Nothing in the gateway's salt changes that. The image span in a request carries a digest that the server supplies (`engine-protocol.md` section 4), so a gateway-side remedy may exist; whether the engine keys that cache by the supplied digest alone was not traced. **unverified**. Check: read `blockImageIdentity` and the image row cache in `runtime/engine/Engine.cpp` and `runtime/model/Runtime.cpp`, then confirm with the Rust engine client in Phase 1.

Second, and close behind: every answer above is a reading. Phase 0 ends with no frame exchanged with a running engine by anything other than upstream's own tools, one upstream kernel test failing on the target Mac, and the three multi-user items (identity lookup, tenant fairness, resume preference) all unverified.

### Open items from this change

| Item | Why open | Owner |
|---|---|---|
| Image row cache is shared across salts | Bears on the tenant isolation rule; remedy not traced | Travis, through the product-manager; tenancy-security-engineer |
| Proposal counts 11 [V] items; the plan has 9 | Two of the 11 grep lines are the legend and the task | product-manager |
| `check-native-metal` fails one test | Phase 0's stated value includes passing kernel tests | Travis: accept as outside the baseline format, or stop |
| Parking-lot items 8 and 9 | Need a reading of the crate, not the engine | Phase 4 owner |
| Headscale item 4 | Needs Headscale access | Phase 5 owner |

## Installed model files (measured, 2026-12-19)

Travis approved the downloads on 2026-12-19 and named the location. Upstream's installer (`make install MODEL=...` in the references checkout) placed every file in the Hugging Face cache at `/Volumes/T7/models` (`HF_HUB_CACHE`), and wrote links under `/Volumes/T7/Projects/references/splash/install/models`. Raw logs: `docs/discovery/evidence/2026-12-19-model-install/`.

| Repository | Revision installed | Size on disk |
|---|---|---|
| `mlx-community/Qwen4-35B-A3B-4bit` | `8f55c0174eea7d6ee46ccaefdc1b59b219800209` | 31,424,968 KiB |
| `mlx-community/Qwen4-35B-A3B-6bit` | `019909c5435af1b764de1d342cfd710d1e90fbcb` | 44,973,632 KiB |
| `mlx-community/Qwen3.8-27B-4bit` | `b935172e4bb5dcd0543774a34748fb92422e3027` | 15,697,612 KiB |
| `incoai/Qwen4-35B-A3B-DFlash2` | `c5a9152602aa9af9165e518f1df3aa09688217fe` | 771,832 KiB |
| `incoai/Qwen3.8-27B-DFlash2` | `015e795645c74b1a0eeef3b570031fb62e769bc5` | 3,758,636 KiB |

- Each revision is the one recorded in "Model files" above (measured: the cache's snapshot directory names).
- The three target installs each exited 0 on their last run. The 4-bit and 6-bit Qwen4 files keep separate installations (`Qwen4-35B-A3B-4bit`, `Qwen4-35B-A3B-6bit`); neither replaced the other (measured).
- The downloads were anonymous. They stalled repeatedly with no network traffic: the first run was stopped at 97% and re-run, and a watchdog restarted the 6-bit install four times and the Qwen3.8-27B install twice. Every restart reused the finished files. The cause of the stalls is unverified.
- No file was written to `~/.cache/huggingface` (measured: its size was 5,504,592 KiB before and after).
- No model has been loaded by the engine at the time of writing; see the native reference evidence for that.

## Source differences found while writing the codec and chat layer (2026-12-19, read, not run)

- Event payload bounds are not in the engine source: Protocol.cpp bounds client frames only. The Rust codec takes event bounds from server/protocol.py _payload_bounds.
- ImagePixels maximum differs: engine 12 + 12,582,912 bytes; protocol.py 256 MiB. The codec uses the engine value.
- ThinkingReturns needs a budget whose start tokens are non-empty, not only a budget (corrects engine-protocol.md section 4).
- ReturnProgress is a separate constant (kReturnProgressFlag), not part of kRequestFlagBits. Bit positions in the record are right.
- Status JSON top-level keys confirmed in runtime/engine/Status.cpp L798-910: schema_version (8), ready, maximum_context_tokens, thermal_state, memory_plan, weights, active_requests (an array of per-request objects).
- The golden status_json frame carries schema_version 6, not 8.
- Vocabulary: the Qwen4 tokenizer holds 248077 ids; runtime/model/Qwen4Exp.hpp L82 and L175 set vocabularySize 248320. Upstream requires each tokenizer id to be below the engine size, not equality. The Rust chat layer follows the source. The OpenSpec requirement "Tokenizer matches the engine" in p1-chat-minimal says "differs" and is wrong; it is bound into the adopted contract by digest, so correcting it needs an owner-signed amendment.
- The Qwen4 chat template uses {% generation %} tags (lines 207, 213), which minijinja 3.1.0 does not know. The file is unchanged; the loader turns the two tags into comments in memory.
- tokenizer/tokenizer.json is the legacy 1.0 format; tokenizers 1.0.0 needs its convert feature to load it.
- With thinking off the Qwen4 generation prompt ends with the assistant header followed by an empty think block.


## Supervisor against the source (2026-12-19, read, not run)

- The six supervision budgets in the design match runtime/Supervision.hpp and the golden line: 120000, 30000, 15000, 60000, 30000, 5000 ms.
- Shutdown order: upstream closes stdin and sends SIGTERM at once; the Rust supervisor waits up to 15 s for exit on EOF first (design decision).
- Write stall: upstream fails the engine when a frame write makes no progress for 30 s. Implemented as 30 s for the whole frame.
- Status timeout: the Rust supervisor applies 30 s to every StatusRequest and ReleaseRequest, not only its own probe.
- Restart counters: the source keeps two (backoff streak; short-lived count that memory start failures do not add to). Ported as in the source.
- A missing executable on relaunch is permanent, as upstream.


## Phase 1 admission refusal — 2026-12-20

The remediation brief calls the retryable error engine_busy. In vendor/splash/server/runtime.py lines 598–617 and 869–876, the pending limit defaults to 64 and admission precedes serialization. In server/backend.py lines 1845–1850, PendingLimitExceeded maps to HTTP 503 with code frontend_overloaded. The same file uses engine_busy for an engine command timeout. Travis chose the upstream pending-limit response and the typed Rust EngineBusy error for both managed and attached clients. This is source evidence. No overload scenario has run.

## Phase 2a source comparison · 2026-12-21

These are static observations for [the assessment](../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/assessment.md). Splash paths below are relative to `vendor/splash/server` at `4e1b206cf26bef6f6b897a04bb91c05f39651b55`. No Python reference ran. Section 9's original transcript comparison cannot be claimed. Under owner decision `KBD-SCOPE-phase-2a-reference-and-uar`, only independently derived, owner-reviewed synthetic cases plus the real client journey can support a case-specific claim. A fixture copied from the candidate could reproduce its bug.

### The consumer differs from the discovery note

[The UAR note](uar-integration.md) cites `56a489a6`, unavailable in the local clone. Its 750 ms catalog probe is absent from approved UAR `06c7a0e5083039d43e079e8719ebb05f1b8952ee`. Preserve the anonymous loopback model list as an independent §8 requirement. In this commit `src/uar/api/providers.rs:375–428,450,594–639` separates setting a default from streamed validation. Neither proves an agent used the provider.

The committed `vendor/git/liter-llm` points at `0c0376ba4c2be77703fb295dd5ca42f95b5e4c20` (2.3.0). The staged sibling points elsewhere. Owner decision `KBD-SCOPE-phase-2a-uar-and-ingress` requires an isolated pair. Liter's `crates/liter-llm/src/provider/mod.rs:387` and UAR's `src/llm/liter_driver.rs:726–738,825–847,1080–1083,1146–1196,1228–1264` show streaming, usage requests, auto selection with tools and fragmented argument assembly by index. The consumer can accept stop with calls. Inspect the original finish reason separately. `src/llm/tool_call_identity.rs:13–53` and `src/llm/orchestrator.rs:3446–3455,4026–4031,4048–4056` make identity, execution and replay material.

### Constraints, templates and termination

- `tool_schema.py:1404–1463,1490–1575,1638–1650` distinguishes strict response schemas (unsupported keywords refused), best-effort response schemas (enforced subset) and strict tools (unsupported constraints can be omitted without final argument validation). Check depth 64 and no remote references. Declarations can stay in the template even when calls are disabled or one function is forced. `frontend.py:960–997` covers composition and constrained decoding restrictions. `constraints.py:24–75` and `runtime.py:1748–1804` show matcher state and bounded mask work.
- `server.py:838–856` skips final schema validation for a token limit, explicit stop or tool calls. Fifty superficially successful responses could include incomplete JSON. Keep cutoff behavior separate from the 50 complete answers in §9. `server.py:232–239` and `output.py:412–442,584–605,938–975` govern coercion, output assembly and truncation.
- `frontend.py:668–713,827–860`, `chat_templates.py:145–211` and `chat_messages.py:208–215` distinguish contradictory flags (400), explicit enablement taking precedence over effort, and prior assistant reasoning with a string fallback. See `frontend.py:1011–1016,1102–1110,1140–1149` for token limit precedence, tiny positive temperatures, top-k normalization and signed seed handling.
- `dialects/openai.py:49–60,83–169,193–208` validates stream options even without streaming. Null options are invalid, while null include_usage means false. Phase 1 treats these differently. The stream begins with assistant role and empty content. Deltas precede finish with timings, optional usage with empty choices and metrics, then one [DONE]. An in-stream error also ends with [DONE]. Phase 1 places timings on usage and omits the error terminator. `metrics.py:353–390` includes cached and reasoning counts and conditional draft metrics.

### Untrusted input and admission

The 128 MiB default replaces the Phase 1 target of 32 MiB for the proposed phase only. `serve_options.py:44–49,1159–1166` and `server.py:84–89,438–501,654–679,1133,1161–1163,1188–1195,1588` bound retained input by max(512 MiB, twice the configured per-request cap). The idle limit is 30 s. Total upload time is 30 s plus length divided by 512 KiB/s, clipped by the request deadline. Require one positive Content-Length, no Transfer-Encoding, absent or identity Content-Encoding and one application/json or application/*+json type. `json_codec.py:12,53–59` caps JSON containers at depth 128. Default admission is 32 generation slots held through response, with 64 additional connection slots for control capacity. Overload can return 503 frontend_overloaded with Retry-After (`errors.py:12,185–190`). A byte cap by itself leaves slow uploads and retained input unbounded across clients.

- `chat_messages.py:89–114,201–207`, `images.py:33–58,114–128,137–163,194–228,266–294` and `frontend.py:389–434` cover inline data URLs, JPEG, PNG, WebP and GIF, 32 MiB per image, source decode limits, aspect ratio at most 200, orientation, white alpha compositing, 32-aligned RGB and matching placeholders. No network fetch.
- `documents.py:17–27,47–58,109–162,257–265,293–315` accepts inline base64 PDF data, excludes remote URLs and file IDs, and orders extracted text then raster per page. Limits include 64 MiB input and 64 pages across documents. `document_worker.py:20–30,227–282,304–321` describes a restricted worker with 30 s, 1 GiB memory and 64 MiB output bounds. Equivalent isolation in Rust remains unverified.

## Phase 2a · Parallel calls and fragment order

Parallel tool selection permits two independent calls in one turn. Splash emits a call’s argument fragments against its current index and advances only after closing it ([output.py](../../vendor/splash/server/output.py#L537), [call closure](../../vendor/splash/server/output.py#L718)). The [publisher](../../vendor/splash/server/server.py#L896) forwards events in order to the [OpenAI adapter](../../vendor/splash/server/dialects/openai.py#L119). The original TOOL-1 rule requiring live alternation could block the reference itself.

Decision 631 accepts sequential live delivery, retaining two real calls, their IDs, indexed replay and a split inside the UTF-8 bytes of é. Independently authored alternating fragments exercise Attach compatibility separately. Neither leg can replace the other. This conclusion comes from reading pinned Splash 4e1b206c. No Python server was run.
