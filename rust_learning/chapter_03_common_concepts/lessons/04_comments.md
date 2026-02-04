# Lesson 4: Comments and Documentation

## 🎯 Single-Line Comments

```rust
// This is a comment
let x = 5;  // End-of-line comment
```

---

## 📝 Multi-Line Comments

```rust
/*
 * This is a multi-line comment
 * spanning multiple lines
 */
```

---

## 📚 Documentation Comments

### Item Documentation
```rust
/// Adds one to the number given.
///
/// # Examples
///
/// ```
/// let five = 5;
/// assert_eq!(6, add_one(5));
/// ```
pub fn add_one(x: i32) -> i32 {
    x + 1
}
```

### Module Documentation
```rust
//! This module contains utilities
//! for mathematical operations.
```

---

## 🎯 Best Practices

✅ **DO:**
- Explain *why*, not *what*
- Document public APIs
- Include examples in docs

❌ **DON'T:**
- State the obvious
- Over-comment
- Leave outdated comments

---

**Next:** [Control Flow](./05_control_flow.md)
