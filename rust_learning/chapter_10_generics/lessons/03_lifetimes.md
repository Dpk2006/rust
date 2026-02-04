# Lesson 3: Validating References with Lifetimes

## 🎯 What are Lifetimes?

Lifetimes ensure references are valid.

**Every reference has a lifetime** - the scope it's valid for.

---

## ⚠️ The Dangling Reference Problem

```rust
// This won't compile:
fn main() {
    let r;
    {
        let x = 5;
        r = &x;  // ❌ x doesn't live long enough
    }
    println!("r: {}", r);
}
```

Rust's borrow checker prevents this!

---

## 📖 Lifetime Annotation Syntax

```rust
&i32        // reference
&'a i32     // reference with explicit lifetime
&'a mut i32 // mutable reference with explicit lifetime
```

**`'a`** is a lifetime parameter (like `T` for types)

---

## 🎯 Lifetimes in Functions

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}
```

**Meaning:** The returned reference will live as long as both input references.

```rust
fn main() {
    let string1 = String::from("long string");
    let result;
    {
        let string2 = String::from("xyz");
        result = longest(string1.as_str(), string2.as_str());
        println!("Longest: {}", result);  // ✅ OK
    }
    // println!("{}", result);  // ❌ Error: string2 dropped
}
```

---

## 📊 Lifetime Elision Rules

Compiler can infer lifetimes in simple cases:

**Rule 1:** Each parameter gets its own lifetime
```rust
fn first_word(s: &str) -> &str  // Inferred: <'a>(s: &'a str) -> &'a str
```

**Rule 2:** If one input lifetime, output gets that lifetime

**Rule 3:** If multiple input lifetimes and one is `&self`, output gets `self`'s lifetime

---

## 🔧 Lifetimes in Structs

```rust
struct ImportantExcerpt<'a> {
    part: &'a str,
}

fn main() {
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().expect("No '.'");
    
    let excerpt = ImportantExcerpt {
        part: first_sentence,
    };
}
```

**The struct can't outlive the reference it holds!**

---

## 🎯 The Static Lifetime

```rust
let s: &'static str = "I have a static lifetime.";
```

**`'static`** - lives for entire program duration

All string literals have `'static` lifetime.

---

## 💡 Putting It All Together

Generics, traits, and lifetimes:

```rust
use std::fmt::Display;

fn longest_with_announcement<'a, T>(
    x: &'a str,
    y: &'a str,
    ann: T,
) -> &'a str
where
    T: Display,
{
    println!("Announcement! {}", ann);
    if x.len() > y.len() {
        x
    } else {
        y
    }
}
```

---

## 🎓 Understanding Lifetimes

**Key insight:** Lifetimes don't change how long references live.

They **describe relationships** between lifetimes of references.

**Think of them as constraints:**
- This output won't outlive this input
- This struct can't outlive this reference

**Next:** [DSA with Generics](./04_dsa_generics.md)
