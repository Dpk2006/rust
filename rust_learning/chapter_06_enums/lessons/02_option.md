# Lesson 2: The Option Enum

## 🎯 What is Option?

Rust doesn't have null! Instead:

```rust
enum Option<T> {
    Some(T),
    None,
}
```

---

## 📖 Using Option

```rust
let some_number = Some(5);
let some_string = Some("a string");
let absent_number: Option<i32> = None;
```

---

## 🎯 Why Option?

Prevents null pointer bugs at compile time!

```rust
let x: i8 = 5;
let y: Option<i8> = Some(5);

// let sum = x + y;  // ❌ Error! Can't add i8 + Option<i8>
```

Must handle the None case:

```rust
match y {
    Some(value) => println!("Sum: {}", x + value),
    None => println!("No value!"),
}
```

---

## 💡 Common Methods

```rust
let x = Some(5);

x.is_some();        // true
x.is_none();        // false
x.unwrap();         // 5 (panics if None!)
x.unwrap_or(0);     // 5 (returns 0 if None)
x.map(|v| v * 2);   // Some(10)
```

**Next:** [Match Expressions](./03_match.md)
