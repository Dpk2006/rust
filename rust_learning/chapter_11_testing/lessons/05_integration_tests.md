# Lesson 5: Integration Tests

## 🎯 What Are Integration Tests?
Tests that use your library as an external user would.

**Location:** `tests/` directory (sibling to `src/`).

```
my_project/
├── Cargo.toml
├── src/
│   └── lib.rs
└── tests/
    └── integration_test.rs
```

## 📝 Writing Integration Tests

**tests/integration_test.rs:**
```rust
use my_project;  // Import your crate

#[test]
fn it_adds_two() {
    assert_eq!(4, my_project::add_two(2));
}
```

**Run:**
```bash
cargo test  # Runs both unit and integration tests
cargo test --test integration_test  # Run specific integration test file
```

## 🏗️ Shared Test Code
If you need helpers for multiple integration tests:

```
tests/
├── common/
│   └── mod.rs  # Helper functions
└── integration_test.rs
```

**tests/common/mod.rs:**
```rust
pub fn setup() {
    // Common setup code
}
```

**tests/integration_test.rs:**
```rust
mod common;

#[test]
fn test_with_setup() {
    common::setup();
    // ...
}
```

**Note:** Files in `tests/common/` won't be run as tests themselves!

## 🚫 Binary Crates
If your project only has `src/main.rs` (no `src/lib.rs`), you cannot write integration tests for it.
**Solution:** Move logic to `lib.rs`, keep `main.rs` thin.
