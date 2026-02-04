# Lesson 1: Accepting Command Line Arguments

## 🎯 Goal
Create a tool that looks like `grep`.
Usage: `cargo run -- searchstring filename.txt`

## 📖 Accessing Args
We use `std::env::args`.

```rust
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    println!("{:?}", args);
}
```

## 🏗️ Saving Arguments
The first argument is the binary name.
```rust
let query = &args[1];
let filename = &args[2];

println!("Searching for {}", query);
println!("In file {}", filename);
```

## ⚠️ Notes
- `collect()` needs a type annotation (`Vec<String>`).
- If user provides no args, this panics (index out of bounds). We'll fix error handling later.
