# dont-leak-types

Keep third-party types out of public signatures unless behind a feature (such as `serde`) or the interop benefit is substantial; `std` types are always fine.

**Why:** A leaked type ties your semver to theirs.

**Binding in:** libraries (code other packages depend on); a strong recommendation in application-only code.

**Sources:** M-DONT-LEAK-TYPES, C-SERDE, C-STABLE

---

## Don't leak external types (M-DONT-LEAK-TYPES)

[Microsoft Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines/), MIT.

Where possible, you should prefer `std`^1 types in public APIs over types coming from external crates. Exceptions should be carefully considered.

Any type in any public API will become part of that API's contract. Since `std` and constituents are the only crates
shipped by default, and since they come with a permanent stability guarantee, their types are the only ones that come without an interoperability risk.

A crate that exposes another crate's type is said to _leak_ that type.

For maximal long term stability your crate should, theoretically, not leak any types. Practically, some leakage
is unavoidable, sometimes even beneficial. We recommend you follow this heuristic:

- [ ] if you can avoid it, do not leak third-party types
- [ ] if you are part of an umbrella crate,^2 you may freely leak types from sibling crates.
- [ ] behind a relevant feature flag, types may be leaked (e.g., `serde`)
- [ ] without a feature _only_ if they give a _substantial benefit_. Most commonly that is interoperability with significant
      other parts of the Rust ecosystem based around these types.

^1 In rare instances, e.g., high performance libraries used from embedded, you might even want to limit yourself to `core` only.

^2 For example, a `runtime` crate might be the umbrella of `runtime_rt`, `runtime_app` and `runtime_clock` As users are
expected to only interact with the umbrella, siblings may leak each others types.


## Data structures implement Serde's `Serialize`, `Deserialize` (C-SERDE)

[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/interoperability.html#c-serde), MIT OR Apache-2.0.

Types that play the role of a data structure should implement `Serialize` and
`Deserialize`.

There is a continuum of types between things that are clearly a data structure
and things that are clearly not, with gray area in between. `LinkedHashMap`
and `IpAddr` are data structures. It would be completely reasonable for
somebody to want to read in a `LinkedHashMap` or `IpAddr` from a JSON file, or
send one over IPC to another process. `LittleEndian` is not a data structure.
It is a marker used by the `byteorder` crate to optimize at compile time for
bytes in a particular order, and in fact an instance of `LittleEndian` can never
exist at runtime. So these are clear-cut examples; the #rust or #serde IRC
channels can help assess more ambiguous cases if necessary.

If a crate does not already depend on Serde for other reasons, it may wish to
gate Serde impls behind a Cargo cfg. This way downstream libraries only need to
pay the cost of compiling Serde if they need those impls to exist.

For consistency with other Serde-based libraries, the name of the Cargo cfg
should be simply `"serde"`. Do not use a different name for the cfg like
`"serde_impls"` or `"serde_serialization"`.

The canonical implementation looks like this when not using derive:

```toml
[dependencies]
serde = { version = "1.0", optional = true }
```

```rust
pub struct T { /* ... */ }

#[cfg(feature = "serde")]
impl Serialize for T { /* ... */ }

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for T { /* ... */ }
```

And when using derive:

```toml
[dependencies]
serde = { version = "1.0", optional = true, features = ["derive"] }
```

```rust
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct T { /* ... */ }
```


## Public dependencies of a stable crate are stable (C-STABLE)

[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/necessities.html#c-stable), MIT OR Apache-2.0.

A crate cannot be stable (>=1.0.0) without all of its public dependencies being
stable.

Public dependencies are crates from which types are used in the public API of
the current crate.

```rust
pub fn do_my_thing(arg: other_crate::TheirThing) { /* ... */ }
```

A crate containing this function cannot be stable unless `other_crate` is also
stable.

Be careful because public dependencies can sneak in at unexpected places.

```rust
pub struct Error {
    private: ErrorImpl,
}

enum ErrorImpl {
    Io(io::Error),
    // Should be okay even if other_crate isn't
    // stable, because ErrorImpl is private.
    Dep(other_crate::Error),
}

// Oh no! This puts other_crate into the public API
// of the current crate.
impl From<other_crate::Error> for Error {
    fn from(err: other_crate::Error) -> Self {
        Error { private: ErrorImpl::Dep(err) }
    }
}
```
