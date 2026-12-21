# Phase 2a dependency review

**Direct pins approved.** Decision 638 approves the four exact versions and features below. Decision 632 approves the two supporting dependencies. The [pin proposal](proposed-pins.toml) records each archive SHA-256, license, published Rust minimum, exact requirement and direct feature request. It is inert. [versions.toml](../../../versions.toml) remains owner-managed. The [workspace](../../../Cargo.toml) and [lockfile](../../../Cargo.lock) remain unchanged.

## Approved direct requirements

| Crate and registry record | Stable at review | Published Rust minimum | Consumer and requested features with defaults off |
| --- | --- | --- | --- |
| [llguidance 1.8.0](https://crates.io/api/v1/crates/llguidance/1.8.0) | 1.11.0 | 1.87 | splash-chat with lark and referencing |
| [jsonschema 0.67.0](https://crates.io/api/v1/crates/jsonschema/0.67.0) | 0.67.0 | 1.85.0 | splash-chat with no additional features |
| [image 0.25.10](https://crates.io/api/v1/crates/image/0.25.10) | 0.25.10 | 1.88.0 | splash-chat with jpeg, png, webp and gif |
| [xberg-native-pdf 1.5.5](https://crates.io/api/v1/crates/xberg-native-pdf/1.5.5) | 1.5.5 | 1.99 | rustysplash-document-worker with no additional features |

### Two approved direct media dependencies

| Crate and registry record | Published Rust minimum | Reason |
| --- | --- | --- |
| [base64 0.23.1](https://crates.io/api/v1/crates/base64/0.23.1) | 1.71.0 | Use the version and checksum already in Cargo.lock. Request std only. Reproduce the pinned [input rules](../../../vendor/splash/server/images.py#L91) for ASCII wrapping, URL-safe substitutions, padding and size checks. |
| [sha2 0.11.3](https://crates.io/api/v1/crates/sha2/0.11.3) | 1.88 | No additional features. Preserve the [image digest](../../../vendor/splash/server/images.py#L256) over the little-endian grid header and RGB bytes, with the first 16 bytes read as two little-endian words. |

Both supporting releases were the current stable versions at review. Travis approved both as direct pins in decision 632. The PDF crate requests both [base64 0.23 and sha2 0.11](https://docs.rs/crate/xberg-native-pdf/1.5.5/source/Cargo.toml). Declare them where the chat layer needs them. A transitive dependency of a separate worker cannot supply a direct import to that layer.

## Risks that affect acceptance

- **TOOL-1 and SCHEMA-1.** The [pinned installation](../../../vendor/splash/install/requirements.txt#L19) selects LLGuidance 1.8.0. Preserve its [Lark grammar inputs](../../../vendor/splash/server/tool_schema.py#L1613), local schema references and [forward-only branch copies](../../../vendor/splash/server/constraints.py#L59). Reject external references before either compiler or validator can retrieve them. Keep the optional LLGuidance validation feature off because the [manifest](https://docs.rs/crate/llguidance/1.8.0/source/Cargo.toml) targets jsonschema 0.29 there. Its [library](https://docs.rs/crate/llguidance/1.8.0/source/src/lib.rs) reexports toktrie. No separate tokenizer crate is proposed. Compare the pinned tokenizer's vocabulary, stop IDs, mask rows and forced runs against independent fixtures.
- **SCHEMA-1 timing.** Disable HTTP, file resolution and TLS defaults and apply the [offline retrieval policy](https://docs.rs/crate/jsonschema/0.67.0/source/src/options.rs). The documented pattern backtracking and size limits do not establish either 50 ms per match or 10 s cumulative matching thread CPU. Require separate enforcement, independently measured triggers and release evidence. The serving validator cannot grade its own answers. The [first series](pattern-calibration/report.md) was inconclusive for C. The [array series](pattern-calibration-c/report.md) supports a proposed workload only. The [feasibility exercise](pattern-feasibility/report.md) missed the original B timing window. Require live interruption under reviewed tolerances.
- **MEDIA-1 codec boundary.** A workspace build can [combine dependency features](https://doc.rust-lang.org/cargo/reference/features.html#feature-unification). The [Xberg manifest](https://docs.rs/crate/xberg-native-pdf/1.5.5/source/Cargo.toml) also requests TIFF on image 0.25 and enables base64 defaults. Even with [four direct codecs](https://docs.rs/crate/image/0.25.10/features), explicitly reject other formats before decoding. Keep TIFF internal to PDF processing. Check pre-decode dimensions, orientation, white compositing, resize rounding and grid alignment against the bound processor and exact reference pixels.
- **MEDIA-1 PDF boundary.** Keep Xberg exclusively in the supervised worker. Require independent page text and raster identities, denied unrelated file and socket access, resource limits and cleanup. [Xberg research](research/xberg.md) records the two operations. A renderer that returns plausible text but drops a vector figure fails. Missing confinement blocks PDF support. No PDFium fallback, OCR or external retrieval.
- **Cross-crate changes.** LLGuidance requests serde_json preserve_order and jsonschema requests [float_roundtrip](https://docs.rs/crate/jsonschema/0.67.0/source/Cargo.toml). Review the effective feature union against exact template bytes and number semantics. Keep existing MiniJinja and tokenizers pins. Preserve protocol and engine independence from HTTP.

## Evidence and limits

On 2026-12-21 the crates.io package records reported all six versions as available and unyanked. For each record the compressed archive streamed from static.crates.io through SHA-256 and its published manifest was read without unpacking files into the workspace. All six archive digests matched the corresponding registry checksums. Context7 supplied the exact image release and Xberg parent release, LLGuidance 1.9.1 and current jsonschema, base64 and sha2 references. Exact archives take precedence for the proposal.

All six published compiler minimums fit the proposed Rust 1.100.1 toolchain. The effective transitive graph, feature union, native components, notices, target compatibility, specific integration calls and runtime limits remain unverified. The three isolated timing exercises reused one scratch lock. Under decision 639 a separate [static graph](pattern-feasibility/static.lock.txt) compiled LLGuidance 1.8.0 with toktrie 1.11.0 and tokenizers 1.0.0. This graph supplies no workspace pins. No workspace resolution, build, tests or inference ran. Final approval must distinguish the proposed direct requirements from the eventual locked graph.
