# return-consumed-arg

A fallible function that consumes an argument returns it inside the error, so the caller can retry without cloning first; likewise return useful by-products the function already computed (the insertion point of a failed search, a replaced value).

**Why:** Avoids defensive clones before every call.

**Sources:** P:idioms/return-consumed-arg-on-error, C-INTERMEDIATE

---

## Return consumed argument on error (P:idioms/return-consumed-arg-on-error)

[Rust Design Patterns (rust-unofficial)](https://rust-unofficial.github.io/patterns/idioms/return-consumed-arg-on-error.html), MPL-2.0.

### Description

If a fallible function consumes (moves) an argument, return that argument back
inside an error.

### Example

```rust
pub fn send(value: String) -> Result<(), SendError> {
    println!("using {value} in a meaningful way");
    // Simulate non-deterministic fallible action.
    use std::time::SystemTime;
    let period = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap();
    if period.subsec_nanos() % 2 == 1 {
        Ok(())
    } else {
        Err(SendError(value))
    }
}

pub struct SendError(String);

fn main() {
    let mut value = "imagine this is very long string".to_string();

    let success = 's: {
        // Try to send value two times.
        for _ in 0..2 {
            value = match send(value) {
                Ok(()) => break 's true,
                Err(SendError(value)) => value,
            }
        }
        false
    };

    println!("success: {success}");
}
```

### Motivation

In case of error you may want to try some alternative way or to retry action in
case of non-deterministic function. But if the argument is always consumed, you
are forced to clone it on every call, which is not very efficient.

The standard library uses this approach in e.g. `String::from_utf8` method. When
given a vector that doesn't contain valid UTF-8, a `FromUtf8Error` is returned.
You can get original vector back using `FromUtf8Error::into_bytes` method.

### Advantages

Better performance because of moving arguments whenever possible.

### Disadvantages

Slightly more complex error types.


## Functions expose intermediate results to avoid duplicate work (C-INTERMEDIATE)

[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/flexibility.html#c-intermediate), MIT OR Apache-2.0.

Many functions that answer a question also compute interesting related data. If
this data is potentially of interest to the client, consider exposing it in the
API.

### Examples from the standard library

- `Vec::binary_search` does not return a `bool` of whether the value was
  found, nor an `Option<usize>` of the index at which the value was maybe found.
  Instead it returns information about the index if found, and also the index at
  which the value would need to be inserted if not found.

- `String::from_utf8` may fail if the input bytes are not UTF-8. In the error
  case it returns an intermediate result that exposes the byte offset up to
  which the input was valid UTF-8, as well as handing back ownership of the
  input bytes.

- `HashMap::insert` returns an `Option<T>` that returns the preexisting value
  for a given key, if any. For cases where the user wants to recover this value
  having it returned by the insert operation avoids the user having to do a second
  hash table lookup.
