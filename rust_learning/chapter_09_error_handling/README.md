# Chapter 9: Error Handling

## 🎯 What You'll Learn
- `panic!` macro for unrecoverable errors
- `Result<T, E>` for recoverable errors
- `?` operator for error propagation
- Creating custom error types
- When to panic vs return Result

## 📚 Lessons
1. **[Unrecoverable Errors with panic!](./lessons/01_panic.md)**
2. **[Recoverable Errors with Result](./lessons/02_result.md)**
3. **[Propagating Errors](./lessons/03_propagating.md)**
4. **[? Operator](./lessons/04_question_mark.md)**
5. **[Custom Errors](./lessons/05_custom_errors.md)**
6. **[To panic! or Not](./lessons/06_when_to_panic.md)**

## 💡 Quick Reference

**panic!** - Unrecoverable
```rust
panic!("Something bad happened!");
```

**Result** - Recoverable
```rust
match some_function() {
    Ok(value) => value,
    Err(e) => handle_error(e),
}
```

**? Operator** - Propagate
```rust
let value = some_function()?;
```

**Next:** [Chapter 10: Generics](../chapter_10_generics/README.md)
