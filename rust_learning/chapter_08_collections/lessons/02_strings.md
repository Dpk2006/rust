# Lesson 2: Strings in Depth

## 🧵 Creating Strings
```rust
let mut s = String::new();
let data = "initial contents";
let s = data.to_string();
let s = String::from("initial contents");
```

## ➕ Updating Strings
```rust
let mut s = String::from("foo");
s.push_str("bar"); // "foobar"
s.push('!');       // "foobar!" (push single char)
```

## 🔗 Concatenation (`+`)
```rust
let s1 = String::from("Hello, ");
let s2 = String::from("world!");
let s3 = s1 + &s2; // Note s1 has been moved and can no longer be used
```
Why `&s2`? Because `+` calls `add(self, s: &str)`.
Why `s1` moved? Because `add` takes ownership of `self`. Efficiency!

## 🧩 Formatting (`format!`)
Easier for complex strings. Doesn't take ownership.
```rust
let s = format!("{}-{}-{}", s1, s2, s3);
```
