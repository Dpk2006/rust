# Lesson 3: References and Borrowing

## 🎯 Objective
Learn to use references without taking ownership.

---

## 📖 What is a Reference?

A reference lets you **refer** to a value without owning it:

```rust
fn main() {
    let s1 = String::from("hello");
    let len = calculate_length(&s1);  // Borrow s1
    
    println!("Length of '{}' is {}", s1, len);  // ✅ s1 still valid!
}

fn calculate_length(s: &String) -> usize {
    s.len()
}  // s goes out of scope, but doesn't drop the String (doesn't own it)
```

**Key:** `&s1` creates a reference, parameter type is `&String`

---

## 🔒 Borrowing Rules

1. At any time, you can have **EITHER**:
   - One mutable reference, **OR**
   - Any number of immutable references
2. References must always be valid

---

## 🔄 Mutable References

```rust
fn main() {
    let mut s = String::from("hello");
    change(&mut s);
    println!("{}", s);  // "hello, world"
}

fn change(s: &mut String) {
    s.push_str(", world");
}
```

---

## ⚠️ The Rules in Action

**✅ OK: Multiple immutable references**
```rust
let s = String::from("hello");
let r1 = &s;
let r2 = &s;
println!("{} and {}", r1, r2);  // OK!
```

**❌ Error: Cannot borrow as mutable more than once**
```rust
let mut s = String::from("hello");
let r1 = &mut s;
let r2 = &mut s;  // ❌ Error!
```

**❌ Error: Cannot have mutable and immutable references together**
```rust
let mut s = String::from("hello");
let r1 = &s;      // Immutable
let r2 = &mut s;  // ❌ Error!
```

---

**Next:** [Mutable References](./04_mutable_refs.md)
