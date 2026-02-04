# Chapter 13: Functional Language Features

## 🎯 What You'll Learn
- Closures: anonymous functions that capture environment
- Iterators: processing sequences of elements
- Performance characteristics
- Functional programming patterns in Rust

## 📚 Lessons
1. **[Iterators Basics](./lessons/01_iterators.md)**
2. **[Closures - Capturing Environment](./lessons/02_closures.md)**
3. **[Closure Type Inference](./lessons/03_closure_types.md)**
4. **[Iterator Adaptors](./lessons/04_iterator_adaptors.md)**
5. **[Creating Custom Iterators](./lessons/05_custom_iterators.md)**
6. **[Performance - Iterators vs Loops](./lessons/06_performance.md)**

## 💡 Key Concepts

### Closures
```rust
let add_one = |x| x + 1;
let result = add_one(5);  // 6
```

### Iterators
```rust
let v = vec![1, 2, 3];
let sum: i32 = v.iter()
    .map(|x| x + 1)
    .filter(|x| x % 2 == 0)
    .sum();
```

## 🧪 Practice
- **Examples**: Run `cargo run --example functional_demo`
- **Exercises**: Complete exercises in `tests/exercises.rs`
- **Quiz**: Test your knowledge with `QUIZ.md`

## 🎯 Why This Matters
- **Zero-cost abstractions**: Iterators compile to same speed as loops
- **Expressive code**: Declarative style is easier to read
- **Fewer bugs**: Iterator chains eliminate off-by-one errors

**Next:** [Chapter 14: Cargo and Crates.io](../chapter_14_cargo/README.md)
