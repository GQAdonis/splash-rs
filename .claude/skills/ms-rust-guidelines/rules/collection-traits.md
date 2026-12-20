# collection-traits

A custom collection provides `iter()`, `iter_mut()`, `IntoIter`/`Iter`/`IterMut` types, `IntoIterator` for the value and both references, `FromIterator` and `Extend`, plus `DoubleEndedIterator`/`ExactSizeIterator` where they fit, with truthful `size_hint()`.

**Why:** It then works everywhere std collections do.

**Binding in:** libraries (code other packages depend on); a strong recommendation in application-only code.

**Sources:** M-COLLECTION-TRAITS, C-ITER, C-ITER-TY, C-COLLECT

---

## Collections implement the appropriate iter traits (M-COLLECTION-TRAITS)

[Microsoft Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines/), MIT.

Custom collections should implement the iterator-facing traits the standard library offers.

Whenever you define a new collection type `Collection<T>` for consumption by third parties, the following traits and types should also be implemented, [see here](https://cheats.rs/#iterators) for more details:

- the structs `IntoIter<T>`, `Iter<T>` and `IterMut<T>`,
- an `impl Iterator` for all of them,
- the methods `c.iter()` and `c.iter_mut()`,
- an `impl IntoIterator` for `Collection<T>`, `&Collection<T>` and `&mut Collection<T>`,
- an `impl FromIterator` for `Collection<T>`,
- an `Extend` for `Collection<T>`,
- `DoubleEndedIterator`, `ExactSizeIterator`, ... as applicable

In addition, make sure you implement `size_hint()` on all iterators and do so truthfully.


## Methods on collections that produce iterators follow `iter`, `iter_mut`, `into_iter` (C-ITER)

[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/naming.html#c-iter), MIT OR Apache-2.0.

Per RFC 199.

For a container with elements of type `U`, iterator methods should be named:

```rust
fn iter(&self) -> Iter             // Iter implements Iterator<Item = &U>
fn iter_mut(&mut self) -> IterMut  // IterMut implements Iterator<Item = &mut U>
fn into_iter(self) -> IntoIter     // IntoIter implements Iterator<Item = U>
```

This guideline applies to data structures that are conceptually homogeneous
collections. As a counterexample, the `str` type is slice of bytes that are
guaranteed to be valid UTF-8. This is conceptually more nuanced than a
homogeneous collection so rather than providing the
`iter`/`iter_mut`/`into_iter` group of iterator methods, it provides
`str::bytes` to iterate as bytes and `str::chars` to iterate as chars.

This guideline applies to methods only, not functions. For example
`percent_encode` from the `url` crate returns an iterator over percent-encoded
string fragments. There would be no clarity to be had by using an
`iter`/`iter_mut`/`into_iter` convention.

### Examples from the standard library

- [`Vec::iter`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.iter)
- [`Vec::iter_mut`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.iter_mut)
- [`Vec::into_iter`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.into_iter)
- [`BTreeMap::iter`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html#method.iter)
- [`BTreeMap::iter_mut`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html#method.iter_mut)


## Iterator type names match the methods that produce them (C-ITER-TY)

[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/naming.html#c-iter-ty), MIT OR Apache-2.0.

A method called `into_iter()` should return a type called `IntoIter` and
similarly for all other methods that return iterators.

This guideline applies chiefly to methods, but often makes sense for functions
as well. For example the [`percent_encode`] function from the `url` crate
returns an iterator type called `PercentEncode`.

These type names make the most sense when prefixed with their owning module, for
example `vec::IntoIter`.

### Examples from the standard library

* `Vec::iter` returns `Iter`
* `Vec::iter_mut` returns `IterMut`
* `Vec::into_iter` returns `IntoIter`
* `BTreeMap::keys` returns `Keys`
* `BTreeMap::values` returns `Values`


## Collections implement `FromIterator` and `Extend` (C-COLLECT)

[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/interoperability.html#c-collect), MIT OR Apache-2.0.

`FromIterator` and `Extend` enable collections to be used conveniently with
the following iterator methods:

- [`Iterator::collect`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.collect)
- [`Iterator::partition`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.partition)
- [`Iterator::unzip`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.unzip)

`FromIterator` is for creating a new collection containing items from an
iterator, and `Extend` is for adding items from an iterator onto an existing
collection.

### Examples from the standard library

- `Vec<T>` implements both `FromIterator<T>` and `Extend<T>`.
