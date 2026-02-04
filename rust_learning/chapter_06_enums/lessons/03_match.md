# Lesson 3: The Match Control Flow Construct

## 🎯 Match is Exhaustive
Rust forces you to handle **every possible case**. No constraints = No bugs.

```rust
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}
```

## 🕸️ Patterns that Bind Values
Enums can hold data. Match lets you extract it!
```rust
enum IpAddr {
    V4(u8, u8, u8, u8),
    V6(String),
}

let ip = IpAddr::V4(127, 0, 0, 1);

match ip {
    IpAddr::V4(a, b, c, d) => println!("{}.{}.{}.{}", a, b, c, d),
    IpAddr::V6(s) => println!("{}", s),
}
```

## 🛡️ Matches with Guards
You can add an `if` condition to a match arm.

```rust
let pair = (2, -2);
match pair {
    (x, y) if x == y => println!("Equal"),
    (x, y) if x + y == 0 => println!("Sum is zero"), // Hits this
    _ => println!("No correlation"),
}
```

## 🏗️ Advanced: Option<T> Optimization
Rust guarantees that `Option<Box<T>>` has the **same size** as a raw pointer.
- `None` is represented as `0` (null).
- `Some(ptr)` is the non-zero pointer.
This means no memory overhead for "null safety"!
