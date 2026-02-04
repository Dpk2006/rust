# Lesson 2: Publishing a Crate to Crates.io

## 🎯 Documentation Comments
Use `///` for public API documentation.

```rust
/// Adds one to the number given.
///
/// # Examples
///
/// ```
/// let arg = 5;
/// let answer = my_crate::add_one(arg);
///
/// assert_eq!(6, answer);
/// ```
pub fn add_one(x: i32) -> i32 {
    x + 1
}
```

Generate docs: `cargo doc --open`

## 📦 Metadata in Cargo.toml
```toml
[package]
name = "my_crate"
version = "0.1.0"
edition = "2021"
authors = ["Your Name <you@example.com>"]
license = "MIT"
description = "A short description"
repository = "https://github.com/yourusername/my_crate"
keywords = ["category", "keywords"]
categories = ["command-line-utilities"]
```

## 🚀 Publishing
```bash
# 1. Create account at crates.io (via GitHub)
# 2. Login
cargo login <your-api-token>

# 3. Publish
cargo publish
```

## 📌 Versioning (SemVer)
- `0.1.0` → `0.1.1`: Bug fix
- `0.1.0` → `0.2.0`: New feature (backward compatible)
- `0.1.0` → `1.0.0`: Breaking change

## ⚠️ Yanking
Remove version without breaking existing users:
```bash
cargo yank --vers 1.0.1
cargo yank --vers 1.0.1 --undo
```
