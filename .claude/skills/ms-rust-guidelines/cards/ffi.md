# FFI

Open this card when writing `extern` functions or blocks, `#[repr(C)]` types, `-sys`/`-ffi` crates, or code shared across dynamic libraries. Its rules extend the rule card in `SKILL.md`: the same scope tags apply, and `rules/<id>.md` (relative to the skill folder) holds each rule's upstream text.

- `native-escape-hatches` `[lib]` Types that wrap native handles offer `unsafe fn from_native` plus `into_native`/`to_native`. _Users can interoperate where your API stops._
- `ffi-boundary` At an FFI boundary, report errors as codes or out-parameters; borrow incoming C strings as `CStr` and keep outgoing `CString`s alive for the whole call; expose opaque, Rust-owned handles; consolidate related types into one wrapper. _Each practice removes a class of memory bugs._
- `ffi-crates` Keep business logic in a safe, idiomatic core crate `foo` with no interop types; a `foo-ffi` crate (exporting to C) or `foo-sys` crate (binding to C) only translates between the two worlds, even if that repeats signatures. _FFI ownership and data models don't belong in Rust APIs._
- `dll-state` Between separately compiled Rust dynamic libraries, pass only `#[repr(C)]` data with no statics, `TypeId` or allocator-owned values. _Each library has its own statics, layouts and type ids._
- `sys-crates` A `-sys` crate builds its native library from `build.rs` (with `cc`, or the native build system's own crate), embeds verifiable sources (downloading, from a verifiable server, only what exceeds crates.io's size limit), makes external tools optional, pre-generates bindgen output, and supports static and dynamic linking. _Native crates must build anywhere too._
