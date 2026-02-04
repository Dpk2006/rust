# Lesson 5: Slices

## 🎯 What is a Slice?

A **reference to a contiguous sequence** of elements.

```rust
let s = String::from("hello world");
let hello = &s[0..5];   // "hello"
let world = &s[6..11];  // "world"
```

---

## 📐 Slice Syntax

```rust
let s = String::from("hello");

&s[0..2]   // "he"
&s[0..=1]  // "he" (inclusive)
&s[..2]    // "he" (from start)
&s[2..]    // "llo" (to end)
&s[..]     // "hello" (entire string)
```

---

## 🎯 String Slices

Type: `&str`

```rust
fn first_word(s: &String) -> &str {
    let bytes = s.as_bytes();
    
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    
    &s[..]
}

fn main() {
    let s = String::from("hello world");
    let word = first_word(&s);
    println!("First word: {}", word);
}
```

---

## 📊 Array Slices

```rust
let a = [1, 2, 3, 4, 5];
let slice = &a[1..3];  // [2, 3]

println!("{:?}", slice);
```

---

## 💡 Why Slices?

**Without slices:**
```rust
fn first_word(s: &String) -> usize {
    // Returns index... but string could change!
}
```

**With slices:**
```rust
fn first_word(s: &str) -> &str {
    // Returns slice - compiler ensures it's valid!
}
```

**Next:** [String vs &str](./06_string_vs_str.md)
