# iterator-boundaries

Functions that only iterate accept `impl IntoIterator`; return `impl Iterator` rather than a freshly built `Vec` unless callers need an owned, indexable collection or the implementation naturally builds one. Application code may use slices and `Vec`.

**Why:** Callers choose how to consume and skip allocations.

**Binding in:** libraries (code other packages depend on); a strong recommendation in application-only code.

**Sources:** G:iterators-vs-owned-collections-in-return-types, G:iterators-vs-slices-in-function-parameters, C-GENERIC, C-NEWTYPE-HIDE

---

## Iterators vs. owned collections in return types (G:iterators-vs-owned-collections-in-return-types)

[Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html#iterators-vs-owned-collections-in-return-types), CC BY 3.0.

Prefer returning iterators (either concrete types or `impl Iterator`) where possible over returning `Vec<T>`.

Note: In application code, returning a `Vec<T>` is fine if it simplifies the code and if flexibility and performance advantages of iterators are not clearly needed.

Exceptions:

*   Most callers will need to construct an owned vector.

*   The function’s implementation naturally constructs a vector.

*   The returned value will likely need to be randomly indexed.

*   The algorithm works better as a `for` loop and the forced allocation doesn’t matter too much.

*   The function’s intended purpose is creating a new owned collection.

*   The function is returning a pre-existing vector.

**Rationale**

Highly reusable library code generally should strive to provide more flexible and performant APIs. Returning an iterator allows callers to choose how to consume the data: collect it into a vector, process it in a loop, or chain further iterator adapters. Some of these options allow users to avoid unnecessary allocations.

In application code, the usage patterns for a function are often easier to predict. If it is clear that performance is not a concern, or that data would be collected into a vector anyway, returning a vector makes for a simpler API.


## Iterators vs. slices in function parameters (G:iterators-vs-slices-in-function-parameters)

[Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html#iterators-vs-slices-in-function-parameters), CC BY 3.0.

Highly reusable library code should accept iterators or `impl IntoIterator` if it only needs to iterate over the input.

Note: In application code, accepting a slice `&[T]` is fine if it simplifies the code and if flexibility and performance advantages of iterators are not clearly needed.

**Rationale**

Highly reusable library code generally should strive to provide more flexible and performant APIs. Functions that accept iterators offer callers:

*   More flexibility (data can be supplied from any collection)

*   Efficiency (data does not need to be copied into a contiguous piece of memory)

*   Composability (the function works better with iterator chains)

In application code, the usage patterns for a function are often easier to predict. If it is clear that performance is not a concern, or that callers would always have a vector anyway, accepting a slice makes for a simpler API.


## Functions minimize assumptions about parameters by using generics (C-GENERIC)

[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/flexibility.html#c-generic), MIT OR Apache-2.0.

The fewer assumptions a function makes about its inputs, the more widely usable
it becomes.

Prefer

```rust
fn foo<I: IntoIterator<Item = i64>>(iter: I) { /* ... */ }
```

over any of

```rust
fn foo(c: &[i64]) { /* ... */ }
fn foo(c: &Vec<i64>) { /* ... */ }
fn foo(c: &SomeOtherCollection<i64>) { /* ... */ }
```

if the function only needs to iterate over the data.

More generally, consider using generics to pinpoint the assumptions a function
needs to make about its arguments.

### Advantages of generics

* _Reusability_. Generic functions can be applied to an open-ended collection of
  types, while giving a clear contract for the functionality those types must
  provide.

* _Static dispatch and optimization_. Each use of a generic function is
  specialized ("monomorphized") to the particular types implementing the trait
  bounds, which means that (1) invocations of trait methods are static, direct
  calls to the implementation and (2) the compiler can inline and otherwise
  optimize these calls.

* _Inline layout_. If a `struct` and `enum` type is generic over some type
  parameter `T`, values of type `T` will be laid out inline in the
  `struct`/`enum`, without any indirection.

* _Inference_. Since the type parameters to generic functions can usually be
  inferred, generic functions can help cut down on verbosity in code where
  explicit conversions or other method calls would usually be necessary.

* _Precise types_. Because generics give a _name_ to the specific type
  implementing a trait, it is possible to be precise about places where that
  exact type is required or produced. For example, a function

  ```rust
  fn binary<T: Trait>(x: T, y: T) -> T
  ```

  is guaranteed to consume and produce elements of exactly the same type `T`; it
  cannot be invoked with parameters of different types that both implement
  `Trait`.

### Disadvantages of generics

* _Code size_. Specializing generic functions means that the function body is
  duplicated. The increase in code size must be weighed against the performance
  benefits of static dispatch.

* _Homogeneous types_. This is the other side of the "precise types" coin: if
  `T` is a type parameter, it stands for a _single_ actual type. So for example
  a `Vec<T>` contains elements of a single concrete type (and, indeed, the
  vector representation is specialized to lay these out in line). Sometimes
  heterogeneous collections are useful; see trait objects.

* _Signature verbosity_. Heavy use of generics can make it more difficult to
  read and understand a function's signature.

### Examples from the standard library

- `std::fs::File::open` takes an argument of generic type `AsRef<Path>`. This
  allows files to be opened conveniently from a string literal `"f.txt"`, a
  `Path`, an `OsString`, and a few other types.


## Newtypes encapsulate implementation details (C-NEWTYPE-HIDE)

[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/future-proofing.html#c-newtype-hide), MIT OR Apache-2.0.

A newtype can be used to hide representation details while making precise
promises to the client.

For example, consider a function `my_transform` that returns a compound iterator
type.

```rust
use std::iter::{Enumerate, Skip};

pub fn my_transform<I: Iterator>(input: I) -> Enumerate<Skip<I>> {
    input.skip(3).enumerate()
}
```

We wish to hide this type from the client, so that the client's view of the
return type is roughly `Iterator<Item = (usize, T)>`. We can do so using the
newtype pattern:

```rust
use std::iter::{Enumerate, Skip};

pub struct MyTransformResult<I>(Enumerate<Skip<I>>);

impl<I: Iterator> Iterator for MyTransformResult<I> {
    type Item = (usize, I::Item);

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}

pub fn my_transform<I: Iterator>(input: I) -> MyTransformResult<I> {
    MyTransformResult(input.skip(3).enumerate())
}
```

Aside from simplifying the signature, this use of newtypes allows us to promise
less to the client. The client does not know _how_ the result iterator is
constructed or represented, which means the representation can change in the
future without breaking client code.

Rust 1.26 also introduces the `impl Trait` feature, which is more concise
than the newtype pattern but with some additional trade offs, namely with `impl
Trait` you are limited in what you can express.  For example, returning an
iterator that impls `Debug` or `Clone` or some combination of the other iterator
extension traits can be problematic.  In summary `impl Trait` as a return type
is probably great for internal APIs and may even be appropriate for public APIs,
but probably not in all cases.  See the ["`impl Trait` for returning complex
types with ease"][impl-trait-2] section of the Edition Guide for more details.

```rust
pub fn my_transform<I: Iterator>(input: I) -> impl Iterator<Item = (usize, I::Item)> {
    input.skip(3).enumerate()
}
```
