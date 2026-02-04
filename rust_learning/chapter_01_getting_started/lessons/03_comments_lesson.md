# Lesson 3: Comments and Documentation

## 🎯 Objective
Learn how to write comments and document your code.

## 📖 Types of Comments

### 1. Single-Line Comments
```rust
// This is a single-line comment
let x = 5; // Comments can be after code too
```

Use `//` for quick notes and explanations.

### 2. Multi-Line Comments
```rust
/*
 * This is a multi-line comment
 * Useful for longer explanations
 * or temporarily disabling code
 */
```

Good for:
- Long explanations
- Commenting out blocks of code during debugging
- Header comments

### 3. Documentation Comments
```rust
/// This function greets someone
/// 
/// # Example
/// ```
/// greet("Alice");
/// ```
fn greet(name: &str) {
    println!("Hello, {}!", name);
}
```

Documentation comments use `///` and support Markdown!

**Key Features:**
- Show up in auto-generated docs (`cargo doc`)
- Support code examples that get tested
- Use Markdown for formatting

### 4. Multi-Line Documentation
```rust
/**
 * More detailed documentation
 * 
 * Can span multiple lines
 * Great for complex explanations
 */
```

## 🎨 Comment Conventions

### Common Markers
```rust
// TODO: Feature to implement later
// FIXME: Known bug that needs fixing
// NOTE: Important information
// HACK: Temporary workaround
```

These are widely recognized conventions that IDEs often highlight.

## 📚 Generating Documentation

Run this command:
```bash
cargo doc --open
```

This creates HTML documentation from your `///` comments!

## ✅ Try It Yourself

Run the example:
```bash
cargo run --example 03_comments
```

Then generate docs:
```bash
cd /home/aadi/LR/rust_learning/chapter_01_getting_started
cargo doc --open
```

## 🧪 Experiments

1. Add documentation to your own functions
2. Try commenting out a line of code with `//`
3. Use `/* */` to disable multiple lines
4. Generate documentation and view it

## 💡 Best Practices

✅ **Do:**
- Write comments that explain **WHY**, not what
- Use documentation comments for public APIs
- Keep comments up-to-date with code changes

❌ **Don't:**
- Over-comment obvious code
- Leave outdated comments
- Use comments instead of clear variable names

### Example
```rust
// ❌ Bad: Obvious comment
let x = 5; // Set x to 5

// ✅ Good: Explains why
let max_retries = 5; // Limit retries to prevent infinite loops
```

## 💡 Key Takeaways

- `//` for single-line comments
- `/* */` for multi-line comments
- `///` for documentation
- `cargo doc` generates HTML docs
- Comment the **why**, not the **what**

---

**Next:** [Lesson 4: Cargo Basics](./04_cargo_lesson.md)
