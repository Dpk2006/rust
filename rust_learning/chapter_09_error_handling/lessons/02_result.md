# Lesson 2: Recovering with Result

## 🎯 The Result Enum
```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

## 📂 File I/O Example
```rust
use std::fs::File;

fn main() {
    let f = File::open("hello.txt");

    let f = match f {
        Ok(file) => file,
        Err(error) => {
            panic!("Problem opening the file: {:?}", error);
        },
    };
}
```

## 🍬 Shortcuts: `unwrap` and `expect`
**`unwrap()`**: "Give me the value or crash."
```rust
let f = File::open("hello.txt").unwrap();
```

**`expect(msg)`**: "Give me the value or crash with THIS message."
```rust
let f = File::open("hello.txt").expect("Failed to open hello.txt");
```
Use `expect` in production code/prototyping so you know *why* it crashed.
Use `match` for recoverable errors (e.g., if file missing, create it).
