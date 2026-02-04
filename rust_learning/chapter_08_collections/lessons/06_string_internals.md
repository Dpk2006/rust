# Lesson 6: String Theory (Internals & UTF-8)

## 🧵 Wrapper Type
A `String` is actually a wrapper around a `Vec<u8>`.
```rust
pub struct String {
    vec: Vec<u8>,
}
```

## 🌍 UTF-8 Encoding
Rust strings are always valid UTF-8.
- ASCII chars (A-Z) take **1 byte**.
- Greek/Cyrillic take **2 bytes**.
- Asian characters take **3 bytes**.
- Emojis take **4 bytes**.

```rust
let len1 = String::from("Hola").len(); // 4
let len2 = String::from("Здравствуйте").len(); // 24 (not 12!)
```

## ⛔ Why no `s[0]`?
Because indices imply O(1) access to the "nth character".
In UTF-8, finding the 3rd character requires scanning bytes 1 and 2 to see how wide they are. It's **O(n)**.
Rust refuses to implement `index` operator to prevent you from writing slow code by accident.

## ✂️ Slicing
You can slice with ranges `&s[0..4]`, but if you cut in the middle of a multi-byte character, Rust will **panic**!
```rust
let s = "Здравствуйте";
// &s[0..1] -> Panic! (First char is 2 bytes)
// &s[0..2] -> "З"
```
**Best Practice:** iterate with `.chars()` or `.bytes()`.
