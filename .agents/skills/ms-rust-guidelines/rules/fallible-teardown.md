# fallible-teardown

`Drop` never fails, panics or blocks: give teardown that can fail or block a consuming method (`close(self) -> Result<…>`) and let `Drop` do only best-effort cleanup.

**Why:** An error inside `drop` has nowhere to go, and a panic there can abort the process.

**Sources:** C-DTOR-FAIL, C-DTOR-BLOCK

---

## Destructors never fail (C-DTOR-FAIL)

[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/dependability.html#c-dtor-fail), MIT OR Apache-2.0.

Destructors are executed while panicking, and in that context a failing
destructor causes the program to abort.

Instead of failing in a destructor, provide a separate method for checking for
clean teardown, e.g. a `close` method, that returns a `Result` to signal
problems. If that `close` method is not called, the `Drop` implementation
should do the teardown and ignore or log/trace any errors it produces.


## Destructors that may block have alternatives (C-DTOR-BLOCK)

[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/dependability.html#c-dtor-block), MIT OR Apache-2.0.

Similarly, destructors should not invoke blocking operations, which can make
debugging much more difficult. Again, consider providing a separate method for
preparing for an infallible, nonblocking teardown.
