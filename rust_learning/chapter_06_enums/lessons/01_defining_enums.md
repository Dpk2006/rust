# Lesson 1: Defining Enums

## 🎯 Enumerations
Enums allow you to define a type by enumerating its possible variants.

```rust
enum IpAddrKind {
    V4,
    V6,
}
```

## 📦 Enums with Data
Rust enums are more powerful than C/Java enums. They can hold data!
```rust
enum IpAddr {
    V4(u8, u8, u8, u8),
    V6(String),
}

let home = IpAddr::V4(127, 0, 0, 1);
let loopback = IpAddr::V6(String::from("::1"));
```

## 🏛️ The Standard Library `Option` Enum
Rust doesn't have Null. It has `Option<T>`.

```rust
enum Option<T> {
    None,
    Some(T),
}

let some_number = Some(5);
let absent_number: Option<i32> = None;
```
to use the value, you MUST handle the `None` case (usually via `match`).
