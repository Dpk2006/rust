# Lesson 2: Reading a File

## 🎯 Goal
Read the content of the file specified in the argument.

## 📖 The `fs` Module
```rust
use std::env;
use std::fs; // New import

fn main() {
    // ... args parsing ...

    println!("In file {}", filename);

    let contents = fs::read_to_string(filename)
        .expect("Something went wrong reading the file");

    println!("With text:\n{}", contents);
}
```

## 🧠 Brain Check
- What if the file doesn't exist? `expect` keeps it simple for now (Panic).
- `read_to_string` returns `Result<String, Error>`.
