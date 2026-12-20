# method-names

Follow std naming: `as_`/`to_`/`into_` by cost and ownership; getters `foo()`/`foo_mut()` without `get_`; `set_foo`, `take_foo`, `replace_foo`; `with_foo(|f| ...)` for scoped access to interior state.

**Why:** Readers predict cost and ownership from the name.

**Sources:** G:naming-methods, G:getters-and-setters, M-UPSTREAM-GUIDELINES, C-CONV, C-GETTER, C-CONV-SPECIFIC

---

## Naming methods (G:naming-methods)

[Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html#naming-methods), CC BY 3.0.

Follow the Rust standard library style for naming methods. See also the guidance on [naming conventions](https://google.github.io/comprehensive-rust/idiomatic/foundations-api-design/predictable-api/naming-conventions.html) in the Comprehensive Rust course.

Specific considerations:

*   Use prefixes such as `as_...()`, `to_...()`, or `into_...()` with the appropriate `self` convention. See also [this section](https://rust-lang.github.io/api-guidelines/naming.html#ad-hoc-conversions-follow-as_-to_-into_-conventions-c-conv) of the Rust API Guidelines and the Clippy lint [`wrong_self_convention`](https://rust-lang.github.io/rust-clippy/master/index.html#wrong_self_convention).


## Getters and setters (G:getters-and-setters)

[Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html#getters-and-setters), CC BY 3.0.

Writing and naming getters and setters should follow these guidelines:

*   `foo()` for a getter that returns a `T` by value.

*   `foo_mut()` for a getter that returns a `&mut T`.

*   `take_foo()` for a getter that “clears” the value (by setting it to `None` or some other default state) and returns the old value.

*   `set_foo()` for a setter that takes a `T` by value.

*   `with_foo()` / `with_mut_foo()` for an accessor that operates via a closure (see details below). Such an accessor is invoked as `object.with_foo(|foo| frob(foo))`.

*   `replace_foo()` for a setter that returns the old value.

Examples

```rust
impl Stuff {
   fn foo(&self) -> &Foo { ...  }
   fn foo_mut(&mut self) -> &mut Foo { ... }

   /// Sets "baz" property to `None` and returns the old value.
   fn take_baz(&mut self) -> Option<Baz> { ... }

   fn set_foo(&mut self, foo: Foo) { ... }

   /// Calls `f` with a borrow of the "bar" property.
   /// Returns the return value of `f`.
   fn with_bar<R>(&self, f: impl FnOnce(&Bar) -> R) -> R { ... }

   /// Calls `f` with a mutable borrow of the "bar" property.
   /// Returns the return value of `f`.
   fn with_mut_bar<R>(&self, f: impl FnOnce(&mut i32) -> R) -> R { ... }

   /// Sets "foo" property to `foo` and returns the old value.
   fn replace_foo(&mut self, foo: Foo) -> Foo  { ... }
}
```

### More on accessors that accept closures

Accessors that accept a closure (`.with_foo()`) are typically invoked as `object.with_foo(|foo| do_something_with(foo))`. They can be a good choice in the following situations:

*   When the property is contained in an interior mutability wrapper (e.g. `Mutex` or `RefCell`). These mechanisms need to constrain access to the property to a scope, and the closure provides this scope. This is usually preferable to directly returning the RAII object that implements the scope (e.g. `MutexGuard<T>`) because the latter would leak an implementation detail.

*   When follow-up work or validation is needed after a property is changed and a `set_foo()` accessor cannot be used (for example because the property’s type is expensive to clone or cannot be cloned at all).

A `with_foo()` accessor will often allow the closure to return a value and forward it by returning it from `with_foo()`.

If you need to provide two closure-accepting accessors, one for read-only access and one for mutable access, it is common to name them `with_foo()` and `with_mut_foo()`. Otherwise, `with_foo()` is often also used for mutating accessors.


## Follow the upstream guidelines (M-UPSTREAM-GUIDELINES)

[Microsoft Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines/), MIT.

The guidelines in this book complement existing Rust guidelines, in particular:

- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/checklist.html)
- [Rust Style Guide](https://doc.rust-lang.org/nightly/style-guide/)
- [Rust Design Patterns](https://rust-unofficial.github.io/patterns//intro.html)
- [Rust Reference - Undefined Behavior](https://doc.rust-lang.org/reference/behavior-considered-undefined.html)

We recommend you read through these as well, and apply them in addition to this book's items. Pay special attention to the ones below, as they are frequently forgotten:

- [ ] [C-CONV](https://rust-lang.github.io/api-guidelines/naming.html#ad-hoc-conversions-follow-as_-to_-into_-conventions-c-conv) - Ad-hoc conversions
  follow  `as_`, `to_`, `into_` conventions
- [ ] [C-GETTER](https://rust-lang.github.io/api-guidelines/naming.html#getter-names-follow-rust-convention-c-getter) - Getter names follow Rust convention
- [ ] [C-COMMON-TRAITS](https://rust-lang.github.io/api-guidelines/interoperability.html#c-common-traits) - Types eagerly implement common traits
  - `Copy`, `Clone`, `Eq`, `PartialEq`, `Ord`, `PartialOrd`, `Hash`, `Default`, `Debug`
  - `Display` where type wants to be displayed
- [ ] [C-CTOR](https://rust-lang.github.io/api-guidelines/predictability.html?highlight=new#constructors-are-static-inherent-methods-c-ctor) -
  Constructors are static, inherent methods
  - In particular, have `Foo::new()`, even if you have `Foo::default()`
- [ ] [C-FEATURE](https://rust-lang.github.io/api-guidelines/naming.html#feature-names-are-free-of-placeholder-words-c-feature) - Feature names
  are free of placeholder words


## Ad-hoc conversions follow `as_`, `to_`, `into_` conventions (C-CONV)

[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/naming.html#c-conv), MIT OR Apache-2.0.

Conversions should be provided as methods, with names prefixed as follows:

| Prefix | Cost | Ownership |
| ------ | ---- | --------- |
| `as_` | Free | borrowed -\> borrowed |
| `to_` | Expensive | borrowed -\> borrowed<br>borrowed -\> owned (non-Copy types)<br>owned -\> owned (Copy types) |
| `into_` | Variable | owned -\> owned (non-Copy types) |

For example:

- `str::as_bytes()` gives a view of a `str` as a slice of UTF-8 bytes, which
  is free. The input is a borrowed `&str` and the output is a borrowed `&[u8]`.
- `Path::to_str` performs an expensive UTF-8 check on the bytes of an
  operating system path. The input and output are both borrowed. It would not be
  correct to call this `as_str` because this method has nontrivial cost at
  runtime.
- `str::to_lowercase()` produces the Unicode-correct lowercase equivalent of a
  `str`, which involves iterating through characters of the string and may
  require memory allocation. The input is a borrowed `&str` and the output is an
  owned `String`.
- `f64::to_radians()` converts a floating point quantity from degrees to
  radians. The input is `f64`. Passing a reference `&f64` is not warranted
  because `f64` is cheap to copy. Calling the function `into_radians` would be
  misleading because the input is not consumed.
- `String::into_bytes()` extracts the underlying `Vec<u8>` of a `String`,
  which is free. It takes ownership of a `String` and returns an owned
  `Vec<u8>`.
- `BufReader::into_inner()` takes ownership of a buffered reader and extracts
  out the underlying reader, which is free. Data in the buffer is discarded.
- `BufWriter::into_inner()` takes ownership of a buffered writer and extracts
  out the underlying writer, which requires a potentially expensive flush of any
  buffered data.

Conversions prefixed `as_` and `into_` typically _decrease abstraction_, either
exposing a view into the underlying representation (`as`) or deconstructing data
into its underlying representation (`into`). Conversions prefixed `to_`, on the
other hand, typically stay at the same level of abstraction but do some work to
change from one representation to another.

When a type wraps a single value to associate it with higher-level semantics,
access to the wrapped value should be provided by an `into_inner()` method. This
applies to wrappers that provide buffering like `BufReader`, encoding or
decoding like `GzDecoder`, atomic access like `AtomicBool`, or any similar
semantics.

If the `mut` qualifier in the name of a conversion method constitutes part of
the return type, it should appear as it would appear in the type. For example
`Vec::as_mut_slice` returns a mut slice; it does what it says. This name is
preferred over `as_slice_mut`.

```rust
// Return type is a mut slice.
fn as_mut_slice(&mut self) -> &mut [T];
```

### More examples from the standard library

- [`Result::as_ref`](https://doc.rust-lang.org/std/result/enum.Result.html#method.as_ref)
- [`RefCell::as_ptr`](https://doc.rust-lang.org/std/cell/struct.RefCell.html#method.as_ptr)
- [`slice::to_vec`](https://doc.rust-lang.org/std/primitive.slice.html#method.to_vec)
- [`Option::into_iter`](https://doc.rust-lang.org/std/option/enum.Option.html#method.into_iter)


## Getter names follow Rust convention (C-GETTER)

[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/naming.html#c-getter), MIT OR Apache-2.0.

With a few exceptions, the `get_` prefix is not used for getters in Rust code.

```rust
pub struct S {
    first: First,
    second: Second,
}

impl S {
    // Not get_first.
    pub fn first(&self) -> &First {
        &self.first
    }

    // Not get_first_mut, get_mut_first, or mut_first.
    pub fn first_mut(&mut self) -> &mut First {
        &mut self.first
    }
}
```

The `get` naming is used only when there is a single and obvious thing that
could reasonably be gotten by a getter. For example `Cell::get` accesses the
content of a `Cell`.

For getters that do runtime validation such as bounds checking, consider adding
unsafe `_unchecked` variants. Typically those will have the following
signatures.

```rust
fn get(&self, index: K) -> Option<&V>;
fn get_mut(&mut self, index: K) -> Option<&mut V>;
unsafe fn get_unchecked(&self, index: K) -> &V;
unsafe fn get_unchecked_mut(&mut self, index: K) -> &mut V;
```

The difference between getters and conversions (C-CONV) can be subtle
and is not always clear-cut. For example `TempDir::path` can be understood as
a getter for the filesystem path of the temporary directory, while
`TempDir::into_path` is a conversion that transfers responsibility for
deleting the temporary directory to the caller. Since `path` is a getter, it
would not be correct to call it `get_path` or `as_path`.

### Examples from the standard library

- [`std::io::Cursor::get_mut`](https://doc.rust-lang.org/std/io/struct.Cursor.html#method.get_mut)
- [`std::pin::Pin::get_mut`](https://doc.rust-lang.org/std/pin/struct.Pin.html#method.get_mut)
- [`std::sync::PoisonError::get_mut`](https://doc.rust-lang.org/std/sync/struct.PoisonError.html#method.get_mut)
- [`std::sync::atomic::AtomicBool::get_mut`](https://doc.rust-lang.org/std/sync/atomic/struct.AtomicBool.html#method.get_mut)
- [`std::collections::hash_map::OccupiedEntry::get_mut`](https://doc.rust-lang.org/std/collections/hash_map/struct.OccupiedEntry.html#method.get_mut)
- [`<[T]>::get_unchecked`](https://doc.rust-lang.org/std/primitive.slice.html#method.get_unchecked)


## Conversions live on the most specific type involved (C-CONV-SPECIFIC)

[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/predictability.html#c-conv-specific), MIT OR Apache-2.0.

When in doubt, prefer `to_`/`as_`/`into_` to `from_`, because they are more
ergonomic to use (and can be chained with other methods).

For many conversions between two types, one of the types is clearly more
"specific": it provides some additional invariant or interpretation that is not
present in the other type. For example, `str` is more specific than `&[u8]`,
since it is a UTF-8 encoded sequence of bytes.

Conversions should live with the more specific of the involved types. Thus,
`str` provides both the `as_bytes` method and the `from_utf8` constructor
for converting to and from `&[u8]` values. Besides being intuitive, this
convention avoids polluting concrete types like `&[u8]` with endless conversion
methods.
