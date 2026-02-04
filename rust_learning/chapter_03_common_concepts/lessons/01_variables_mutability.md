# Lesson 1: Variables and Mutability

## 🎯 Objective
Master Rust's unique approach to variables and mutability.

---

## 🔒 Immutability by Default

In Rust, variables are **immutable by default**:

```rust
fn main() {
    let x = 5;
    println!("x = {}", x);
    // x = 6;  // ❌ Error: cannot assign twice to immutable variable
}
```

**Why?**
- Prevents accidental changes
- Enables compiler optimizations
- Catches bugs at compile time
- Thread safety

---

## 🔓 Mutable Variables

Use `mut` to make variables mutable:

```rust
fn main() {
    let mut x = 5;
    println!("x = {}", x);
    x = 6;  // ✅ OK with mut
    println!("x = {}", x);
}
```

---

## 🎭 Shadowing

You can declare a new variable with the same name:

```rust
fn main() {
    let x = 5;
    let x = x + 1;  // New variable, shadows previous
    {
        let x = x * 2;  // Shadows in inner scope
        println!("Inner x = {}", x);  // 12
    }
    println!("Outer x = {}", x);  // 6
}
```

### Shadowing vs Mutation

**Shadowing:**
```rust
let x = 5;
let x = x + 1;  // New variable
let x = "hello";  // Can even change type!
```

**Mutation:**
```rust
let mut x = 5;
x = x + 1;  // Same variable
// x = "hello";  // ❌ Error: can't change type
```

---

## 📐 Constants

Constants are **always** immutable:

```rust
const MAX_POINTS: u32 = 100_000;
const PI: f64 = 3.14159;

fn main() {
    println!("Max points: {}", MAX_POINTS);
}
```

**Rules:**
- Use `const`, not `let`
- Type must be annotated
- Can be declared globally
- Must be constant expression (computed at compile time)
- Use SCREAMING_SNAKE_CASE naming

### Constants vs Immutable Variables

| Feature | const | let |
|---------|-------|-----|
| Global scope | ✅ | ❌ |
| Type annotation | Required | Optional |
| Compile-time value | Yes | No |
| Can be shadowed | No | Yes |

---

**Next:** [Data Types Deep Dive](./02_data_types.md)
