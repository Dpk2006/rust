# Lesson 3: Pattern Syntax

## 🎯 Matching Literals
```rust
match x {
    1 => println!("one"),
    2 => println!("two"),
    _ => println!("anything"),
}
```

## 📛 Named Variables
```rust
let x = Some(5);

match x {
    Some(50) => println!("Got 50"),
    Some(y) => println!("Matched, y = {:?}", y),  // Shadows outer y
    _ => println!("Default"),
}
```

## | Multiple Patterns
```rust
match x {
    1 | 2 => println!("one or two"),
    3 => println!("three"),
    _ => println!("anything else"),
}
```

## ..= Range Matching
```rust
match x {
    1..=5 => println!("one through five"),
    _ => println!("something else"),
}

match c {
    'a'..='z' => println!("lowercase"),
    'A'..='Z' => println!("uppercase"),
    _ => println!("something else"),
}
```

## 🔧 Destructuring

### Structs
```rust
struct Point { x: i32, y: i32 }

let p = Point { x: 0, y: 7 };

let Point { x, y } = p;  // Destructure

// Or match specific values
match p {
    Point { x: 0, y } => println!("On y-axis at {}", y),
    Point { x, y: 0 } => println!("On x-axis at {}", x),
    Point { x, y } => println!("({}, {})", x, y),
}
```

### Enums
```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}

match msg {
    Message::Quit => {},
    Message::Move { x, y } => println!("Move to ({}, {})", x, y),
    Message::Write(text) => println!("Text: {}", text),
}
```

## 🙈 Ignoring Values

### _ Ignores Entire Value
```rust
fn foo(_: i32, y: i32) {
    println!("y = {}", y);
}
```

### _variable Ignores but Binds
```rust
let _x = 5;  // No unused variable warning
```

### .. Ignores Remaining
```rust
let numbers = (2, 4, 8, 16, 32);

match numbers {
    (first, .., last) => {
        println!("first: {}, last: {}", first, last);
    }
}
```

## 🛡️ Match Guards
```rust
let num = Some(4);

match num {
    Some(x) if x < 5 => println!("less than five: {}", x),
    Some(x) => println!("{}", x),
    None => (),
}
```

## @ Bindings
```rust
match msg {
    Message::Hello { id: id_variable @ 3..=7 } => {
        println!("Found id in range: {}", id_variable)
    },
    Message::Hello { id: 10..=12 } => {
        println!("Found id in another range")
    },
    Message::Hello { id } => {
        println!("Found some other id: {}", id)
    },
}
```
