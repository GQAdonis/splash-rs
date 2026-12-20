# private-fields

Keep struct fields private behind methods unless the struct is passive data with no invariants; a public field commits you to its name, type and representation for good.

**Why:** Private fields let the representation change without a breaking release.

**Binding in:** libraries (code other packages depend on); a strong recommendation in application-only code.

**Sources:** C-STRUCT-PRIVATE

---

## Structs have private fields (C-STRUCT-PRIVATE)

[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/future-proofing.html#c-struct-private), MIT OR Apache-2.0.

Making a field public is a strong commitment: it pins down a representation
choice, _and_ prevents the type from providing any validation or maintaining any
invariants on the contents of the field, since clients can mutate it arbitrarily.

Public fields are most appropriate for `struct` types in the C spirit: compound,
passive data structures. Otherwise, consider providing getter/setter methods and
hiding fields instead.
