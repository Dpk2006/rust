# Lesson 1: Defining Enums

## 🎯 What is an Enum?

Define a type with multiple variants.

```rust
enum IpAddrKind {
    V4,
    V6,
}
```

---

## 📖 Using Enums

```rust
let four = IpAddrKind::V4;
let six = IpAddrKind::V6;
```

---

## 🎯 Enums with Data

```rust
enum IpAddr {
    V4(u8, u8, u8, u8),
    V6(String),
}

let home = IpAddr::V4(127, 0, 0, 1);
let loopback = IpAddr::V6(String::from("::1"));
```

---

## 💡 Powerful Example

```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

impl Message {
    fn call(&self) {
        // method body
    }
}
```

**Next:** [Option Enum](./02_option.md)
