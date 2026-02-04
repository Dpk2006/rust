# Chapter 1 Quiz: Getting Started with Rust

Test your knowledge of Chapter 1! Try to answer without looking at the materials first.

---

## Section 1: Fundamentals (Questions 1-7)

### Question 1
What are the three main goals of Rust?
- A) Speed, Simplicity, Scalability
- B) Safety, Speed, Concurrency
- C) Security, Stability, Simplicity
- D) Syntax, Semantics, Speed

### Question 2
Which command installs Rust on Linux/macOS?
- A) `apt-get install rust`
- B) `npm install -g rust`
- C) `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
- D) `pip install rust`

### Question 3
What is the entry point of a Rust program?
- A) `fn start()`
- B) `fn main()`
- C) `function main()`
- D) `def main():`

### Question 4
What's the difference between `println` and `println!`?
- A) They are the same
- B) `println!` is a macro, `println` is a function
- C) `println` is deprecated
- D) `println!` is faster

### Question 5
Which command creates a new Rust project?
- A) `rust new myproject`
- B) `cargo init myproject`
- C) `cargo new myproject`
- D) `rustc create myproject`

### Question 6
What file contains your project's configuration and dependencies?
- A) `package.json`
- B) `Cargo.toml`
- C) `config.rs`
- D) `dependencies.txt`

### Question 7
Which command compiles but doesn't create an executable (fastest way to check code)?
- A) `cargo build`
- B) `cargo run`
- C) `cargo check`
- D) `cargo test`

---

## Section 2: Code Understanding (Questions 8-15)

### Question 8
What will this code print?
```rust
fn main() {
    println!("Value: {}", 42);
}
```
- A) `Value: {}`
- B) `Value: 42`
- C) `42`
- D) Error: won't compile

### Question 9
Which line has correct syntax?
- A) `println!(Hello, world!);`
- B) `println!("Hello, world!")`
- C) `println!("Hello, world!");`
- D) `print("Hello, world!");`

### Question 10
What type of comment is `/// This function does X`?
- A) Regular comment
- B) Multi-line comment
- C) Documentation comment
- D) Debug comment

### Question 11
What will this print?
```rust
fn main() {
    let x = 10;
    println!("x = {:b}", x);
}
```
- A) `x = 10`
- B) `x = 1010`
- C) `x = A`
- D) Error: won't compile

### Question 12
Which command runs a specific example file?
- A) `cargo run examples/hello.rs`
- B) `cargo run --example hello`
- C) `cargo example hello`
- D) `cargo exec hello`

### Question 13
What does `{:.2}` do in println! formatting?
- A) Pads to 2 characters
- B) Shows 2 decimal places
- C) Shows 2 significant figures
- D) Repeats the value 2 times

### Question 14
Which builds an optimized release version?
- A) `cargo build`
- B) `cargo build -O`
- C) `cargo build --release`
- D) `cargo optimize`

### Question 15
What's the correct way to write a multi-line comment?
- A) `// Line 1`<br>`// Line 2`
- B) `/* This is`<br>`a comment */`
- C) Both A and B
- D) `''' Comment '''`

---

## Section 3: Cargo & Tooling (Questions 16-22)

### Question 16
What does `cargo fmt` do?
- A) Formats your code
- B) Deletes the target folder
- C) Runs the program
- D) Fixes compiler errors

### Question 17
Which tool provides helpful linting warnings?
- A) `cargo lint`
- B) `cargo clippy`
- C) `cargo warn`
- D) `cargo check`

### Question 18
Where are build artifacts stored?
- A) `build/`
- B) `out/`
- C) `target/`
- D) `bin/`

### Question 19
What's the difference between `cargo build` and `cargo run`?
- A) No difference
- B) `cargo run` builds and runs, `cargo build` only builds
- C) `cargo run` is faster
- D) `cargo build` runs tests

### Question 20
Which command generates HTML documentation?
- A) `cargo doc`
- B) `cargo docs --open`
- C) `cargo doc --open`
- D) `cargo generate-docs`

### Question 21
What edition of Rust is current (as of 2023)?
- A) 2015
- B) 2018
- C) 2021
- D) 2024

### Question 22
What command updates Rust to the latest version?
- A) `cargo update`
- B) `rustc --update`
- C) `rustup update`
- D) `rust update`

---

## Section 4: True or False (Questions 23-28)

### Question 23
True or False: Rust has a garbage collector like Java or Python.
- A) True
- B) False

### Question 24
True or False: You should always use `rustc` directly instead of `cargo` for projects.
- A) True
- B) False

### Question 25
True or False: `println!` is a function.
- A) True
- B) False

### Question 26
True or False: Rust uses ahead-of-time compilation.
- A) True
- B) False

### Question 27
True or False: `Cargo.lock` should be manually edited.
- A) True
- B) False

### Question 28
True or False: `cargo check` is faster than `cargo build`.
- A) True
- B) False

---

## Section 5: Best Practices (Questions 29-30)

### Question 29
What's the recommended indentation in Rust?
- A) 2 spaces
- B) 4 spaces
- C) Tabs
- D) No standard

### Question 30
Which workflow is recommended while developing?
- A) `cargo build` after every change
- B) `cargo check` frequently, `cargo build` when needed
- C) Only `cargo run` when done coding
- D) Use `rustc` directly

---

<details>
<summary><b>Click here for answers</b></summary>

## Answer Key

1. **B** - Safety, Speed, Concurrency
2. **C** - `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
3. **B** - `fn main()`
4. **B** - `println!` is a macro, `println` is a function
5. **C** - `cargo new myproject`
6. **B** - `Cargo.toml`
7. **C** - `cargo check`
8. **B** - `Value: 42`
9. **C** - `println!("Hello, world!");`
10. **C** - Documentation comment
11. **B** - `x = 1010` (binary representation)
12. **B** - `cargo run --example hello`
13. **B** - Shows 2 decimal places
14. **C** - `cargo build --release`
15. **C** - Both A and B
16. **A** - Formats your code
17. **B** - `cargo clippy`
18. **C** - `target/`
19. **B** - `cargo run` builds and runs, `cargo build` only builds
20. **C** - `cargo doc --open`
21. **C** - 2021
22. **C** - `rustup update`
23. **B** - False (Rust doesn't have a GC)
24. **B** - False (use cargo for projects)
25. **B** - False (it's a macro)
26. **A** - True
27. **B** - False (it's auto-generated)
28. **A** - True
29. **B** - 4 spaces
30. **B** - `cargo check` frequently, `cargo build` when needed

## Scoring Guide
- 28-30: 🏆 Excellent! You mastered Chapter 1!
- 24-27: 🌟 Great job! Minor review needed
- 20-23: ✅ Good! Review a few concepts
- 15-19: 📚 Review the chapter and try again
- Below 15: 🔄 Re-read the chapter carefully

</details>

---

**When you're ready, move on to Chapter 2: Programming a Guessing Game!**
