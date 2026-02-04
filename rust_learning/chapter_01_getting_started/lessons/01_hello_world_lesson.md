# Lesson 1: Hello World

## 🎯 Objective
Write and run your first Rust program!

## 📖 The Code

```rust
fn main() {
    println!("Hello, world!");
}
```

## 🔍 Breaking It Down

### `fn main()`
- `fn` keyword declares a function
- `main` is special - it's where your program starts
- `()` means the function takes no parameters
- Every Rust program must have a `main` function

### `println!`
- The `!` means this is a **macro**, not a function
- Macros are more powerful than functions (we'll learn why later)
- `println!` prints text with a newline at the end

### String Literals
- Text in Rust is wrapped in double quotes: `"Hello, world!"`
- Single quotes are for single characters: `'a'`

### Semicolons
- Most statements end with `;`
- Tells Rust "this statement is complete"

## ✅ Try It Yourself

Run the example:
```bash
cargo run --example 01_hello_world
```

## 🧪 Experiment

Try modifying the code:
1. Change the message
2. Add multiple `println!` statements
3. Try removing the `!` and see what happens
4. Try removing the `;` and see the error

## 💡 Key Takeaways

- Every program needs a `main` function
- `println!` is a macro (note the `!`)
- Strings use double quotes
- Statements end with semicolons

---

**Next:** [Lesson 2: Variables and Printing](./02_variables_lesson.md)
