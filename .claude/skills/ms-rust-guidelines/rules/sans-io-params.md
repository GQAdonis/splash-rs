# sans-io-params

Code that only reads or writes a stream takes `impl Read`/`impl Write` (or the async equivalents), not a `File` or a socket.

**Why:** Parsing stays testable and independent of where bytes come from.

**Sources:** M-IMPL-IO, C-RW-VALUE

---

## Accept `impl 'IO'` where feasible ('sans IO') (M-IMPL-IO)

[Microsoft Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines/), MIT.

Functions and types that only need to perform one-shot I/O during initialization should be written "[sans-io](https://www.firezone.dev/blog/sans-io)",
and accept some `impl T`, where `T` is the appropriate I/O trait, effectively outsourcing I/O work to another type:

```rust
// Bad, caller must provide a File to parse the given data. If this
// data comes from the network, it'd have to be written to disk first.
fn parse_data(file: File) {}
```

```rust
// Much better, accepts
// - Files,
// - TcpStreams,
// - Stdin,
// - &[u8],
// - UnixStreams,
// ... and many more.
fn parse_data(data: impl std::io::Read) {}
```

Synchronous functions should use [`std::io::Read`](https://doc.rust-lang.org/std/io/trait.Read.html) and
[`std::io::Write`](https://doc.rust-lang.org/std/io/trait.Write.html). Asynchronous _functions_ targeting more than one runtime should use
[`futures::io::AsyncRead`](https://docs.rs/futures/latest/futures/io/trait.AsyncRead.html) and similar.
_Types_ that need to perform runtime-specific, continuous I/O should follow M-RUNTIME-ABSTRACTED instead.


## Generic reader/writer functions take `R: Read` and `W: Write` by value (C-RW-VALUE)

[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/interoperability.html#c-rw-value), MIT OR Apache-2.0.

The standard library contains these two impls:

```rust
impl<'a, R: Read + ?Sized> Read for &'a mut R { /* ... */ }

impl<'a, W: Write + ?Sized> Write for &'a mut W { /* ... */ }
```

That means any function that accepts `R: Read` or `W: Write` generic parameters
by value can be called with a mut reference if necessary.

In the documentation of such functions, briefly remind users that a mut
reference can be passed. New Rust users often struggle with this. They may have
opened a file and want to read multiple pieces of data out of it, but the
function to read one piece consumes the reader by value, so they are stuck. The
solution would be to leverage one of the above impls and pass `&mut f` instead
of `f` as the reader parameter.

### Examples

- `flate2::read::GzDecoder::new`
- `flate2::write::GzEncoder::new`
- `serde_json::from_reader`
- `serde_json::to_writer`
