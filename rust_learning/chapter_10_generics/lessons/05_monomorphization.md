# Lesson 5: Monomorphization & Performance

## 🏭 Zero-Cost Abstractions
Rust generics are NOT like Java generics (Type Erasure).
They are like C++ Templates.

When you compile:
```rust
fn print_item<T: Display>(item: T) {
    println!("{}", item);
}

print_item(5);        // i32
print_item("hello");  // &str
```

**Compiler generates TWO functions:**
```rust
fn print_item_i32(item: i32) { ... }
fn print_item_str(item: &str) { ... }
```
This is called **Monomorphization**.

## ⚖️ Pros & Cons
**Pros:**
- **Speed:** The code is optimized specifically for `i32` or `&str`. Static dispatch. No runtime overhead.

**Cons:**
- **Binary Size:** Your compiled program gets larger (Code Bloat) because functionality is duplicated for every concrete type used.

## 🆚 Trait Objects (Dynamic Dispatch)
If you want one function to handle multiple types at runtime (e.g., a list of different shapes), you use `&dyn Trait`.
This uses a **VTable** (Virtual Method Table). It's slower (pointer indirection), but generates less code and is more flexible.

**Rule:** Default to Generics (`<T>`). Switch to Trait Objects (`Box<dyn T>`) only if you need heterogeneous collections or to reduce binary size.
