# Lesson 3: Random Numbers with the `rand` Crate

## 🎯 Objective
Learn to generate random numbers using external crates.

---

## 📦 What is a Crate?

**Crate** = Rust's term for a library/package

- Like npm packages (JavaScript)
- Like pip packages (Python)
- Like gems (Ruby)

**Registry:** [crates.io](https://crates.io) - Rust's package repository

---

## 🎲 The `rand` Crate

Most popular crate for random number generation.

### Adding `rand` to Your Project

**1. Edit `Cargo.toml`:**
```toml
[dependencies]
rand = "0.8"
```

**2. Download dependency:**
```bash
cargo build
```

Cargo automatically:
- Downloads `rand` v0.8.x
- Downloads `rand`'s dependencies
- Compiles everything
- Creates `Cargo.lock` (dependency lockfile)

---

## 🔢 Generating Random Numbers

### Basic Random Integer

```rust
use rand::Rng;  // Import the Rng trait

fn main() {
    let secret_number = rand::thread_rng().gen_range(1..=100);
    println!("Secret number: {}", secret_number);
}
```

---

## 🔍 Breaking It Down

### `use rand::Rng;`
- Imports the `Rng` trait
- **Trait** = like interface/protocol
- Defines methods for random number generation
- Must be in scope to use `.gen_range()`

### `rand::thread_rng()`
- Creates a random number generator
- **Thread-local** = each thread gets its own generator
- Returns `ThreadRng` type
- Automatically seeded (no need to seed manually!)

### `.gen_range(1..=100)`
- Method from `Rng` trait
- Generates number in range
- `1..=100` means 1 to 100 **inclusive**
- Returns random integer in that range

---

## 📐 Range Syntax

Rust has two range types:

### Exclusive Range `..`
```rust
let num = rng.gen_range(1..100);  // 1 to 99 (excludes 100)
```

### Inclusive Range `..=`
```rust
let num = rng.gen_range(1..=100); // 1 to 100 (includes 100)
```

**Use inclusive for intuitive "1 to 100" ranges!**

---

## 🎰 Different Random Types

### Random Integer
```rust
let num: i32 = rand::thread_rng().gen();  // Any i32
let num: u8 = rand::thread_rng().gen();   // Any u8 (0-255)
```

### Random Float
```rust
let num: f64 = rand::thread_rng().gen();  // 0.0 to 1.0
let num = rand::thread_rng().gen_range(0.0..10.0);  // 0.0 to 10.0
```

### Random Boolean
```rust
let coin_flip: bool = rand::random();  // true or false
```

---

## 🎲 Practical Examples

### Dice Roll
```rust
use rand::Rng;

fn roll_dice() -> u8 {
    rand::thread_rng().gen_range(1..=6)
}

fn main() {
    println!("You rolled: {}", roll_dice());
}
```

### Random Choice
```rust
use rand::Rng;

fn main() {
    let choices = ["Rock", "Paper", "Scissors"];
    let index = rand::thread_rng().gen_range(0..choices.len());
    println!("Computer chose: {}", choices[index]);
}
```

### Random Password
```rust
use rand::Rng;

fn main() {
    let mut password = String::new();
    for _ in 0..8 {
        let ch = rand::thread_rng().gen_range(b'a'..=b'z') as char;
        password.push(ch);
    }
    println!("Password: {}", password);
}
```

---

## 📊 Understanding Cargo.toml

```toml
[package]
name = "my_project"
version = "0.1.0"
edition = "2021"

[dependencies]
rand = "0.8"  # Version specification
```

### Version Specifications

| Format | Meaning | Example |
|--------|---------|---------|
| `"0.8"` | Compatible with 0.8.x | 0.8.0, 0.8.5, but not 0.9.0 |
| `"0.8.5"` | Exact version or compatible | 0.8.5, 0.8.6, not 0.8.4 |
| `"=0.8.5"` | Exact version only | Only 0.8.5 |
| `">=0.8"` | At least 0.8 | 0.8.0, 0.9.0, 1.0.0 |

**Default:** `"0.8"` = `"^0.8"` (caret requirement)

---

## 🔒 Cargo.lock

After running `cargo build`, you'll see `Cargo.lock`:

```toml
[[package]]
name = "rand"
version = "0.8.5"
# ... exact versions of all dependencies
```

**Purpose:**
- Locks exact versions
- Ensures reproducible builds
- Updated with `cargo update`
- Commit to git for binaries
- Optional for libraries

---

## 🧪 Advanced: Custom Seeds

```rust
use rand::{Rng, SeedableRng};
use rand::rngs::StdRng;

fn main() {
    let seed = [0u8; 32];  // Fixed seed
    let mut rng = StdRng::from_seed(seed);
    
    // Always generates same sequence
    println!("{}", rng.gen_range(1..=100));
}
```

**Use cases:**
- Reproducible tests
- Procedural generation (games)
- Debugging

---

## ✅ Try It

Run the example:
```bash
cargo run --example 03_random
```

---

## 💡 Key Takeaways

✅ Add crates in `Cargo.toml` `[dependencies]`  
✅ `cargo build` downloads and compiles dependencies  
✅ `use rand::Rng` to import random number methods  
✅ `rand::thread_rng()` creates a random generator  
✅ `.gen_range(1..=100)` for inclusive ranges  
✅ `..` is exclusive, `..=` is inclusive  
✅ `Cargo.lock` locks exact versions  

---

## 🎓 Why Use External Crates?

**Benefits:**
- 🚀 Don't reinvent the wheel
- 🔒 Battle-tested, secure code
- 📈 Community-maintained
- ⚡ Performance optimized

**Popular crates:**
- `rand` - Random numbers
- `serde` - Serialization
- `tokio` - Async runtime
- `clap` - CLI arguments

---

**Next:** [Lesson 4: Comparing Values](./04_comparing.md)
