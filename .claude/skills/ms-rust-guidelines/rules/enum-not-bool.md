# enum-not-bool

Use a two-variant `enum` instead of a `bool` parameter whose meaning is unclear at the call site; represent a set of independent flags with `bitflags`, not an enum.

**Why:** `render(doc, Mode::Draft)` reads; `render(doc, true)` doesn't.

**Sources:** G:prefer-enum-over-bool-in-apis, C-CUSTOM-TYPE, C-BITFLAG

---

## Prefer `enum` over `bool` in APIs (G:prefer-enum-over-bool-in-apis)

[Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html#prefer-enum-over-bool-in-apis), CC BY 3.0.

Use `enum` function parameters instead of `bool` in cases where the purpose of the parameter is not obvious.

If you do use `bool`, consider using an inline comment to document the purpose of the `bool` in an argument list.


## Arguments convey meaning through types, not `bool` or `Option` (C-CUSTOM-TYPE)

[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/type-safety.html#c-custom-type), MIT OR Apache-2.0.

Prefer

```rust
let w = Widget::new(Small, Round)
```

over

```rust
let w = Widget::new(true, false)
```

Core types like `bool`, `u8` and `Option` have many possible interpretations.

Use a deliberate type (whether enum, struct, or tuple) to convey interpretation
and invariants. In the above example, it is not immediately clear what `true`
and `false` are conveying without looking up the argument names, but `Small` and
`Round` are more suggestive.

Using custom types makes it easier to expand the options later on, for example
by adding an `ExtraLarge` variant.

See the newtype pattern (C-NEWTYPE) for a no-cost way to wrap existing types
with a distinguished name.


## Types for a set of flags are `bitflags`, not enums (C-BITFLAG)

[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/type-safety.html#c-bitflag), MIT OR Apache-2.0.

Rust supports `enum` types with explicitly specified discriminants:

```rust
enum Color {
    Red = 0xff0000,
    Green = 0x00ff00,
    Blue = 0x0000ff,
}
```

Custom discriminants are useful when an `enum` type needs to be serialized to an
integer value compatibly with some other system/language. They support
"typesafe" APIs: by taking a `Color`, rather than an integer, a function is
guaranteed to get well-formed inputs, even if it later views those inputs as
integers.

An `enum` allows an API to request exactly one choice from among many. Sometimes
an API's input is instead the presence or absence of a set of flags. In C code,
this is often done by having each flag correspond to a particular bit, allowing
a single integer to represent, say, 32 or 64 flags. Rust's `bitflags` crate
provides a typesafe representation of this pattern.

```rust
use bitflags::bitflags;

bitflags! {
    struct Flags: u32 {
        const FLAG_A = 0b00000001;
        const FLAG_B = 0b00000010;
        const FLAG_C = 0b00000100;
    }
}

fn f(settings: Flags) {
    if settings.contains(Flags::FLAG_A) {
        println!("doing thing A");
    }
    if settings.contains(Flags::FLAG_B) {
        println!("doing thing B");
    }
    if settings.contains(Flags::FLAG_C) {
        println!("doing thing C");
    }
}

fn main() {
    f(Flags::FLAG_A | Flags::FLAG_C);
}
```
