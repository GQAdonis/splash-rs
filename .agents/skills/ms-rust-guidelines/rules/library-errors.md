# library-errors

Give each operation family its own error struct, not one crate-wide enum: it holds a `Backtrace` and the upstream cause, keeps any `ErrorKind` private behind `is_xxx()` methods, implements `Debug`, `Display` and `std::error::Error`, and is `Send + Sync`; never use `()` as an error type.

**Why:** Callers get context and an error API that can evolve.

**Overrides upstream:** Google's style guide suggests making error types `Copy`; Microsoft's error structs hold a `Backtrace` and a cause, so they can't be. C-GOOD-ERR asks for a short, lowercase `Display` message and allows a unit-struct error when there is nothing to carry; the card follows Microsoft, whose error always captures a backtrace and whose `Display` prints a summary, the backtrace and the cause.

**Binding in:** libraries (code other packages depend on); a strong recommendation in application-only code.

**Sources:** M-ERRORS-CANONICAL-STRUCTS, C-GOOD-ERR

---

## Errors are canonical structs (M-ERRORS-CANONICAL-STRUCTS)

[Microsoft Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines/), MIT.

Errors should be a situation-specific `struct` that contain a [`Backtrace`](https://doc.rust-lang.org/stable/std/backtrace/struct.Backtrace.html),
a possible upstream error cause, and helper methods.

Simple crates usually expose a single error type `Error`, complex crates may expose multiple types, for example
`AccessError` and `ConfigurationError`. Error types should provide helper methods for additional information that allows callers to handle the error.

A simple error might look like so:

```rust
pub struct ConfigurationError {
    backtrace: Backtrace,
}

impl ConfigurationError {
    pub(crate) fn new() -> Self {
        Self { backtrace: Backtrace::capture() }
    }
}

// Impl Debug + Display
```

Where appropriate, error types should provide contextual error information, for example:

```rust
impl ConfigurationError {
    pub fn config_file(&self) -> &Path { }
}
```

If your API does mixed operations, or depends on various upstream libraries, store an `ErrorKind`.
Error kinds, and more generally enum-based errors, should not be used to avoid creating separate public error types when there is otherwise no error overlap:

```rust
// Prefer this
fn download_iso() -> Result<(), DownloadError> {}
fn start_vm() -> Result<(), VmError> {}

// Over that
fn download_iso() -> Result<(), GlobalEverythingErrorEnum> {}
fn start_vm() -> Result<(), GlobalEverythingErrorEnum> {}

// However, not every function warrants a new error type. Errors
// should be general enough to be reused.
fn parse_json() -> Result<(), ParseError> {}
fn parse_toml() -> Result<(), ParseError> {}
```

If you do use an inner `ErrorKind`, that enum should not be exposed directly for future-proofing reasons,
as otherwise you would expose your callers to _all_ possible failure modes, even the ones you consider internal
and unhandleable. Instead, expose various `is_xxx()` methods as shown below:

```rust
#[derive(Debug)]
pub(crate) enum ErrorKind {
    Io(std::io::Error),
    Protocol
}

#[derive(Debug)]
pub struct HttpError {
    kind: ErrorKind,
    backtrace: Backtrace,
}

impl HttpError {
    pub fn is_io(&self) -> bool { matches!(self.kind, ErrorKind::Io(_)) }
    pub fn is_protocol(&self) -> bool { matches!(self.kind, ErrorKind::Protocol) }
}
```

Most upstream errors don't provide a backtrace. You should capture one when creating an `Error` instance, either via one of
your `Error::new()` flavors, or when implementing `From<UpstreamError> for Error {}`.

Error structs must properly implement `Display` that renders as follows:

```rust
impl Display for MyError {
    // Print a summary sentence what happened.
    // Print `self.backtrace`.
    // Print any additional upstream 'cause' information you might have.
}
```

Errors must also implement `std::error::Error`:

```rust
impl std::error::Error for MyError { }
```

Lastly, if you happen to emit lots of errors from your crate, consider creating a private `bail!()` helper macro to simplify error instantiation.

> ###  When You Get Backtraces
>
> Backtraces are an invaluable debug tool in complex or async code, since  errors might _travel_ far through a callstack before being surfaced.
>
> That said, they are a _development_ tool, not a _runtime_ diagnostic, and by default `Backtrace::capture()` will **not** capture
> backtraces, as they have a large overhead, e.g., 4μs per capture on the author's PC.
>
> Instead, Rust evaluates a [set of environment variables](https://doc.rust-lang.org/stable/std/backtrace/index.html#environment-variables), such as
> `RUST_BACKTRACE`, and only walks the call frame when explicitly asked. Otherwise it captures an empty trace, at the cost of only a few CPU instructions.


## Error types are meaningful and well-behaved (C-GOOD-ERR)

[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/interoperability.html#c-good-err), MIT OR Apache-2.0.

An error type is any type `E` used in a `Result<T, E>` returned by any public
function of your crate. Error types should always implement the
`std::error::Error` trait which is the mechanism by which error handling
libraries like `error-chain` abstract over different types of errors, and
which allows the error to be used as the `source()` of another error.

Additionally, error types should implement the `Send` and `Sync` traits. An
error that is not `Send` cannot be returned by a thread run with
`thread::spawn`. An error that is not `Sync` cannot be passed across threads
using an `Arc`. These are common requirements for basic error handling in a
multithreaded application.

`Send` and `Sync` are also important for being able to package a custom error
into an IO error using `std::io::Error::new`, which requires a trait bound of
`Error + Send + Sync`.

One place to be vigilant about this guideline is in functions that return Error
trait objects, for example `reqwest::Error::get_ref`. Typically `Error +
Send + Sync + 'static` will be the most useful for callers. The addition of
`'static` allows the trait object to be used with `Error::downcast_ref`.

Never use `()` as an error type, even where there is no useful additional
information for the error to carry.

- `()` does not implement `Error` so it cannot be used with error handling
  libraries like `error-chain`.
- `()` does not implement `Display` so a user would need to write an error
  message of their own if they want to fail because of the error.
- `()` has an unhelpful `Debug` representation for users that decide to
  `unwrap()` the error.
- It would not be semantically meaningful for a downstream library to implement
  `From<()>` for their error type, so `()` as an error type cannot be used with
  the `?` operator.

Instead, define a meaningful error type specific to your crate or to the
individual function. Provide appropriate `Error` and `Display` impls. If there
is no useful information for the error to carry, it can be implemented as a unit
struct.

```rust
use std::error::Error;
use std::fmt::Display;

// Instead of this...
fn do_the_thing() -> Result<Wow, ()>

// Prefer this...
fn do_the_thing() -> Result<Wow, DoError>

#[derive(Debug)]
struct DoError;

impl Display for DoError { /* ... */ }
impl Error for DoError { /* ... */ }
```

The error message given by the `Display` representation of an error type should
be lowercase without trailing punctuation, and typically concise.

`Error::description()` should not be implemented. It has been deprecated and users should
always use `Display` instead of `description()` to print the error.

### Examples from the standard library

- `ParseBoolError` is returned when failing to parse a bool from a string.

### Examples of error messages

- "unexpected end of file"
- "provided string was not \`true\` or \`false\`"
- "invalid IP address syntax"
- "second time provided was later than self"
- "invalid UTF-8 sequence of {} bytes from index {}"
- "environment variable was not valid unicode: {:?}"
