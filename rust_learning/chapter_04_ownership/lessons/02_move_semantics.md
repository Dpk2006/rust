# Lesson 2: Move Semantics

## 🎯 Understanding Moves

When you assign heap data, Rust **moves** ownership:

```rust
let s1 = String::from("hello");
let s2 = s1;  // s1 is moved to s2

// println!("{}", s1);  // ❌ Error: s1 no longer valid
println!("{}", s2);     // ✅ OK
```

---

## 🧠 Why Moves?

Without moves, we'd have **double-free** error:

```
// Hypothetical (not Rust)
s1 owns "hello" in memory
s2 = s1  // Both point to same memory
// When s1 drops: free memory
// When s2 drops: free same memory again! ❌ Double-free bug!
```

**Rust solution:** Transfer ownership (move)

---

## 📋 Copy vs Move

**Stack data → Copy:**
```rust
let x = 5;
let y = x;  // Copy
// Both x and y are valid
```

**Heap data → Move:**
```rust
let s1 = String::from("hello");
let s2 = s1;  // Move
// Only s2 is valid
```

---

## 🔄 Clone for Deep Copy

```rust
let s1 = String::from("hello");
let s2 = s1.clone();  // Explicit deep copy

println!("s1 = {}, s2 = {}", s1, s2);  // ✅ Both valid
```

**Warning:** Clone is expensive! Only use when needed.

---

## 🎯 Functions Transfer Ownership

```rust
fn main() {
    let s = String::from("hello");
    takes_ownership(s);  // s moved into function
    
    // println!("{}", s);  // ❌ Error: s no longer valid
}

fn takes_ownership(some_string: String) {
    println!("{}", some_string);
}  // some_string goes out of scope, dropped
```

---

## 🔄 Returning Ownership

```rust
fn main() {
    let s1 = gives_ownership();
    let s2 = String::from("hello");
    let s3 = takes_and_gives_back(s2);
    
    // s1 and s3 are valid, s2 is not
}

fn gives_ownership() -> String {
    let some_string = String::from("yours");
    some_string  // Returned, ownership moved
}

fn takes_and_gives_back(a_string: String) -> String {
    a_string  // Returned, ownership moved
}
```

**Next:** [References & Borrowing](./03_references.md)
