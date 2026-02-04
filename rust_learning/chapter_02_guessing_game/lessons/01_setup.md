# Lesson 1: Setting Up the Guessing Game Project

## 🎯 Objective
Set up the project structure and understand what we're building.

---

## 🎮 What We're Building

A number guessing game with these features:
1. Generate a random secret number (1-100)
2. Prompt the player for a guess
3. Compare guess to secret number
4. Tell player if guess is too high or too low
5. Repeat until player guesses correctly
6. Count number of guesses

---

## 📦 Project Setup

The project has already been created for you:

```bash
cd /home/aadi/LR/rust_learning/chapter_02_guessing_game
```

Let's look at `Cargo.toml`:

```toml
[package]
name = "chapter_02_guessing_game"
version = "0.1.0"
edition = "2021"

[dependencies]
rand = "0.8"  # We'll add this for random numbers
```

---

## 🔧 Adding Dependencies

We need the `rand` crate for random numbers.

**Add to Cargo.toml:**
```toml
[dependencies]
rand = "0.8"
```

**Download the dependency:**
```bash
cargo build
```

This downloads and compiles `rand` and all its dependencies.

---

## 📚 What is `rand`?

- **Crate:** Rust's term for a library/package
- **`rand`:** Popular random number generation library
- **Version `0.8`:** We specify which version to use
- **From crates.io:** Rust's package registry (like npm, PyPI)

---

## 🗂️ Project Structure

```
chapter_02_guessing_game/
├── Cargo.toml          # Dependencies and config
├── Cargo.lock          # Exact dependency versions (auto-generated)
├── src/
│   └── main.rs         # Our game code will go here
├── lessons/            # Learning materials
├── examples/           # Step-by-step examples
└── tests/              # Practice exercises
```

---

## 📝 Initial Code

Let's start with a simple skeleton in `src/main.rs`:

```rust
use std::io;

fn main() {
    println!("Guess the number!");
    println!("Please input your guess.");

    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    println!("You guessed: {}", guess);
}
```

**Run it:**
```bash
cargo run
```

---

## 🔍 Breaking Down the Code

### `use std::io;`
- Imports the input/output library from the standard library (`std`)
- Similar to `import` in Python or `#include` in C

### `let mut guess = String::new();`
- Creates a **mutable** string variable
- `String::new()` creates an empty String
- `mut` makes it mutable (changeable)

### `io::stdin()`
- Gets a handle to standard input (keyboard)

### `.read_line(&mut guess)`
- Reads a line of input
- `&mut guess` passes a mutable reference to our string
- Input is appended to the string

### `.expect("Failed to read line")`
- Error handling (we'll learn more later)
- If reading fails, program crashes with this message

---

## 🧪 Try It

Run the code:
```bash
cargo run
```

Type a number and press Enter. It should echo your input!

---

## 💡 Key Concepts Introduced

✅ **External crates** - Using code from crates.io  
✅ **`use` statements** - Importing libraries  
✅ **Mutable variables** - `let mut`  
✅ **String type** - Growable text  
✅ **Method calls** - `stdin().read_line()`  
✅ **References** - `&mut guess`  
✅ **Error handling** - `.expect()`

---

## 📋 What's Next?

In the next lessons:
1. Learn more about user input
2. Generate random numbers
3. Compare values
4. Add loops
5. Handle errors properly
6. Build the complete game!

---

**Next:** [Lesson 2: User Input](./02_input.md)
