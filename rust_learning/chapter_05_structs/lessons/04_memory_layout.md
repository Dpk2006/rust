# Lesson 4: Struct Memory Layout & Ownership (Advanced)

## 🧠 Memory Layout
Rust guarantees that structs are contiguous in memory. However, the *order* of fields is not guaranteed to match your code (unless you use `#[repr(C)]`). Rust reorders fields to minimize "padding" and save memory.

### Alignment & Padding
CPUs read memory in chunks (e.g., 8 bytes).
```rust
struct Foo {
    a: u8,   // 1 byte
    b: u32,  // 4 bytes (needs 4-byte boundaries)
    c: u8,   // 1 byte
}
```
**Without optimization:** 1 + (3 pad) + 4 + 1 + (3 pad) = 12 bytes.
**With Rust optimization:** Reorders to `b, a, c` -> 4 + 1 + 1 + (2 pad) = 8 bytes!

## 🔐 Ownership in Structs
When a struct owns data (like `String`), the struct *is* the owner.
```rust
struct User {
    username: String, // User OWNS this string
}

let u1 = User { username: String::from("alice") };
let u2 = u1; // MOVES the whole struct (including username)
// println!("{}", u1.username); // ❌ Error: u1 moved
```

### References in Structs
If you want a struct to hold a reference, you need **Lifetimes** (Chapter 10).
```rust
// struct UserRef {
//     username: &str, // ❌ Error: Missing lifetime specifier
// }
```
**Rule of Thumb:** Until Chapter 10, always use owned types (`String`, `Vec`) in structs.

## 🏗️ Tuple Structs Deep Dive
Useful for "Type Safety Wrapper" (Newtype Pattern).
```rust
struct Millimeters(u32);
struct Meters(u32);

fn add_meters(m1: Meters, m2: Meters) -> Meters {
    Meters(m1.0 + m2.0)
}
// add_meters(Millimeters(1000), Meters(1)); // ❌ Compile Error! Safe!
```
