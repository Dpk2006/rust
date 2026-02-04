# Chapter 1: Getting Started with Rust

> **Welcome to Rust!** This chapter introduces you to the Rust programming language and gets you up and running.

## 🎯 What You'll Learn

- Installing Rust and setting up your environment
- Writing and running your first Rust program
- Understanding Rust's compilation process
- Using Cargo, Rust's powerful build tool

---

## 📚 Lessons

Work through these lessons in order:

1. **[Hello World](./lessons/01_hello_world_lesson.md)** - Your first Rust program
   ```bash
   cargo run --example 01_hello_world
   ```

2. **[Variables and Printing](./lessons/02_variables_lesson.md)** - Learn variables and printf formatting
   ```bash
   cargo run --example 02_variables
   ```

3. **[Comments](./lessons/03_comments_lesson.md)** - Document your code
   ```bash
   cargo run --example 03_comments
   ```

4. **[Cargo Basics](./lessons/04_cargo_lesson.md)** - Master Rust's build tool
   ```bash
   cargo run --example 04_cargo_demo
   ```

---

## ✅ Practice

After completing the lessons, test your skills:

```bash
cargo test
```

Fix the exercises in `tests/exercises.rs`

**Stuck?** Check [lessons/solutions.md](./lessons/solutions.md) (but try solving them yourself first!)

---

## 📊 Quiz

Ready to test your knowledge?

```bash
cat QUIZ.md
```

30 questions covering everything from this chapter!

---

## 🚀 Quick Start

If you're completely new:

1. **Install Rust:**
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Verify installation:**
   ```bash
   rustc --version
   cargo --version
   ```

3. **Start with Lesson 1:**
   ```bash
   cat lessons/01_hello_world_lesson.md
   cargo run --example 01_hello_world
   ```

---

## 💡 Learning Path

```
Read Lesson → Run Example → Experiment → Next Lesson
→ Complete All Lessons → Practice Exercises → Take Quiz
```

---

## 📖 Key Concepts Summary

- **Rust** emphasizes safety, speed, and concurrency
- **`rustc`** is the Rust compiler
- **Cargo** is your best friend for project management
- **`fn main()`** is the entry point of every program
- **`println!`** is a macro for printing (note the `!`)

---

**Next Chapter:** [Programming a Guessing Game](../chapter_02_guessing_game/README.md)
