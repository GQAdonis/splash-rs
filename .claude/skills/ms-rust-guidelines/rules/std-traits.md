# std-traits

Implement the standard trait (`FromStr`, `From`, `Default`, `Display`, `Iterator`, ...) rather than only a look-alike inherent method (an inherent method may sit beside it as the essential entry point, see `trait-or-inherent`), and `#[derive]` whenever a derive fits.

**Why:** Generic code, `?` and `collect` work with std traits.

**Sources:** G:implement-known-standard-library-traits-instead-of-custom-methods, G:use-derive-if-possible, C-CONV-TRAITS

---

## Implement known standard library traits instead of custom methods (G:implement-known-standard-library-traits-instead-of-custom-methods)

[Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html#implement-known-standard-library-traits-instead-of-custom-methods), CC BY 3.0.

If a method matches the purpose and behavior of a standard library trait, implement that trait. For example, instead of writing `fn from_str(&str) -> Self` on `Foo`, you should `impl FromStr for Foo`.

It is acceptable to have both the method and the trait impl for discoverability reasons.

For context, see Clippy lint [`should_implement_trait`](https://rust-lang.github.io/rust-clippy/master/index.html#should_implement_trait) ([list of traits](https://github.com/rust-lang/rust-clippy/blob/928349795f9f28f54e69bd0f0ffeed33de5e272a/clippy_lints/src/methods/mod.rs#L3940-L3971)).


## Use `#[derive()]` if possible (G:use-derive-if-possible)

[Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html#use-derive-if-possible), CC BY 3.0.

Manual implementations should be avoided if they can be expressed as a `#[derive()]`.


## Conversions use the standard traits `From`, `AsRef`, `AsMut` (C-CONV-TRAITS)

[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/interoperability.html#c-conv-traits), MIT OR Apache-2.0.

The following conversion traits should be implemented where it makes sense:

- [`From`](https://doc.rust-lang.org/std/convert/trait.From.html)
- [`TryFrom`](https://doc.rust-lang.org/std/convert/trait.TryFrom.html)
- [`AsRef`](https://doc.rust-lang.org/std/convert/trait.AsRef.html)
- [`AsMut`](https://doc.rust-lang.org/std/convert/trait.AsMut.html)

The following conversion traits should never be implemented:

- [`Into`](https://doc.rust-lang.org/std/convert/trait.Into.html)
- [`TryInto`](https://doc.rust-lang.org/std/convert/trait.TryInto.html)

These traits have a blanket impl based on `From` and `TryFrom`. Implement those
instead.

### Examples from the standard library

- `From<u16>` is implemented for `u32` because a smaller integer can always be
  converted to a bigger integer.
- `From<u32>` is *not* implemented for `u16` because the conversion may not be
  possible if the integer is too big.
- `TryFrom<u32>` is implemented for `u16` and returns an error if the integer is
  too big to fit in `u16`.
- `From<Ipv6Addr>` is implemented for `IpAddr`, which is a type that can
  represent both v4 and v6 IP addresses.
