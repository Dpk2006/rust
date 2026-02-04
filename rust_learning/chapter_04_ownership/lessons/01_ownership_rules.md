# Lesson 1: The Ownership Rules

## 🎯 Three Rules of Ownership

1. Each value in Rust has an **owner**
2. There can only be **one owner** at a time
3. When the owner goes out of scope, the value is **dropped**

---

## 📖 What is Ownership?

Ownership is how Rust manages memory without a garbage collector.

###Stack vs Heap

**Stack:**
- Fast, automatic
- Fixed size data
- LIFO (Last In, First Out)

**Heap:**
- Slower, manual management
- Dynamic size data
- Rust manages this with ownership!

---

## 🔍 Example: String Ownership

```rust
fn main() {
    let s = String::from("hello");  // s owns the string
    // s is valid here
}  // s goes out of scope, memory is freed automatically
```

---

## 🚫 Move  Semantics

```rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;  // s1 MOVED to s2
    
    // println!("{}", s1);  // ❌ Error! s1 no longer valid
    println!("{}", s2);     // ✅ OK
}
```

**Why?** Prevents double-free error!

---

## 📋 Copy Types

Simple types implement `Copy` trait:

```rust
fn main() {
    let x = 5;
    let y = x;  // x is copied, not moved
    
    println!("x = {}, y = {}", x, y);  // ✅ Both valid!
}
```

**Copy types:**
- All integers (i32, u64, etc.)
- bool
- char
- Floats (f32, f64)
- Tuples of Copy types

---

## 🎯 Functions and Ownership

```rust
fn main() {
    let s = String::from("hello");
    takes_ownership(s);  // s moved into function
    // println!("{}", s);  // ❌ Error! s no longer valid
    
    let x = 5;
    makes_copy(x);  // x copied
    println!("{}", x);  // ✅ OK! x still valid
}

fn takes_ownership(some_string: String) {
    println!("{}", some_string);
}  // some_string dropped here

fn makes_copy(some_integer: i32) {
    println!("{}", some_integer);
}
```

---

## ✅ Key Takeaways

✅ Each value has one owner  
✅ Owner goes out of scope → value dropped  
✅ Assignment moves heap data  
✅ Stack data is copied  
✅ Function calls transfer ownership

**Next:** [Move Semantics](./02_move_semantics.md)
