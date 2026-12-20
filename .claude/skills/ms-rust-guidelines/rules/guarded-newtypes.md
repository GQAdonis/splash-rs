# guarded-newtypes

A newtype that encodes an invariant enforces it: the field is private, at least one constructor is fallible (`from_x() -> Result`), conversions from weaker types use `TryFrom`/`FromStr` (never an infallible `From`), and any panicking `new()` is preferably `const`.

**Why:** The invariant is checked once, at the boundary, and trusted after.

**Sources:** M-STRONG-TYPES-GUARD, C-VALIDATE

---

## Newtypes guard their invariants (M-STRONG-TYPES-GUARD)

[Microsoft Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines/), MIT.

When introducing a strong type or newtype that exists to encode an invariant (a non-empty string, a percentage, a port number, a sanitized path, ...), the type itself must enforce that invariant where applicable.

Construction should be fallible, returning a proper error when the invariant cannot be upheld, rather than handing the responsibility off to every user:

```rust
// Bad, creates a new type but enforces nothing. Every caller now has to
// re-check that the value is actually a valid month, defeating the point of
// having a dedicated type.
pub struct Month(pub u8);

impl Month {
    pub fn new(value: u8) -> Self { ... }
}

// Good, the invariant (1..=12) is checked once, at the boundary, and
// every later use of `Month` can rely on it.
pub struct Month(u8);

impl Month {
    pub fn from_u8(value: u8) -> Result<Self, DateError> { ... }
}
```

This means for any newtype that is non-total:

- It must have at least one fallible constructor (e.g., `fn from_foo(...) -> Result<Self, _>`).
- Additional panicking constructors are allowed (e.g., `new`), and should preferably be `const`.
- Conversions from weaker types into the newtype must be fallible (`TryFrom`/`FromStr`).
- Infallible `From` implementations may not be offered.

> ###  Why `const`?
>
> Const constructors allows them to be used inside `const {}` blocks, which surfaces these violations as errors. This enables
> users to do `let month_due = const { Month::new(14) }` and avoids hitting these paths during runtime.


## Functions validate their arguments (C-VALIDATE)

[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/dependability.html#c-validate), MIT OR Apache-2.0.

Rust APIs do _not_ generally follow the [robustness principle]: "be conservative
in what you send; be liberal in what you accept".

Instead, Rust code should _enforce_ the validity of input whenever practical.

Enforcement can be achieved through the following mechanisms (listed in order of
preference).

### Static enforcement

Choose an argument type that rules out bad inputs.

For example, prefer

```rust
fn foo(a: Ascii) { /* ... */ }
```

over

```rust
fn foo(a: u8) { /* ... */ }
```

where `Ascii` is a _wrapper_ around `u8` that guarantees the highest bit is
zero; see newtype patterns (C-NEWTYPE) for more details on creating typesafe
wrappers.

Static enforcement usually comes at little run-time cost: it pushes the costs to
the boundaries (e.g. when a `u8` is first converted into an `Ascii`). It also
catches bugs early, during compilation, rather than through run-time failures.

On the other hand, some properties are difficult or impossible to express using
types.

### Dynamic enforcement

Validate the input as it is processed (or ahead of time, if necessary). Dynamic
checking is often easier to implement than static checking, but has several
downsides:

1. Runtime overhead (unless checking can be done as part of processing the
   input).
2. Delayed detection of bugs.
3. Introduces failure cases, either via `panic!` or `Result`/`Option` types,
   which must then be dealt with by client code.

#### Dynamic enforcement with `debug_assert!`

Same as dynamic enforcement, but with the possibility of easily turning off
expensive checks for production builds.

#### Dynamic enforcement with opt-out

Same as dynamic enforcement, but adds sibling functions that opt out of the
checking.

The convention is to mark these opt-out functions with a suffix like
`_unchecked` or by placing them in a `raw` submodule.

The unchecked functions can be used judiciously in cases where (1) performance
dictates avoiding checks and (2) the client is otherwise confident that the
inputs are valid.
