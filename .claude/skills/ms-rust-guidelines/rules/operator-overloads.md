# operator-overloads

Overload operators only for their mathematical or logical meaning.

**Why:** Operators carry expectations.

**Sources:** G:avoid-overloading-for-non-mathematical-purposes, C-OVERLOAD

---

## Avoid overloading for non-mathematical purposes (G:avoid-overloading-for-non-mathematical-purposes)

[Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html#avoid-overloading-for-non-mathematical-purposes), CC BY 3.0.

Use operator overloads for their original mathematical/logical purpose, not just to make the code more concise (as “syntax sugar”).


## Operator overloads are unsurprising (C-OVERLOAD)

[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/predictability.html#c-overload), MIT OR Apache-2.0.

Operators with built in syntax (`*`, `|`, and so on) can be provided for a type
by implementing the traits in `std::ops`. These operators come with strong
expectations: implement `Mul` only for an operation that bears some resemblance
to multiplication (and shares the expected properties, e.g. associativity), and
so on for the other traits.
