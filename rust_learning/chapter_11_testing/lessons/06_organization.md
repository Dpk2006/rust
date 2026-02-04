# Lesson 6: Test Organization Best Practices

## 🎯 Unit Tests Location
**In the same file as the code** they test, inside a `tests` module.

```rust
// src/lib.rs
pub fn add_two(a: i32) -> i32 {
    a + 2
}

#[cfg(test)]
mod tests {
    use super::*;  // Import from parent module

    #[test]
    fn it_adds_two() {
        assert_eq!(4, add_two(2));
    }
}
```

## 🔐 Testing Private Functions
Unit tests are in the same scope, so they **can** test private functions!

```rust
fn internal_adder(a: i32, b: i32) -> i32 {  // Not pub!
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn internal() {
        assert_eq!(4, internal_adder(2, 2));  // ✅ Works!
    }
}
```

## 📂 Test Organization Summary

**Unit Tests:**
- Same file as code
- `#[cfg(test)] mod tests { ... }`
- Can test private items
- Run with `cargo test`

**Integration Tests:**
- `tests/` directory
- Each file is a separate crate
- Only test public API
- Use `mod common;` for shared helpers

**Doc Tests:**
- In `///` doc comments
- Automatically run with `cargo test`
- Great for examples!

## 🚀 Running Specific Tests
```bash
cargo test                    # All tests
cargo test test_name          # Tests containing "test_name"
cargo test --lib              # Only unit tests
cargo test --test file_name   # Specific integration test
cargo test -- --ignored       # Run tests marked with #[ignore]
```

## 🏷️ Ignoring Tests
```rust
#[test]
#[ignore]
fn expensive_test() {
    // Takes long time
}
```
