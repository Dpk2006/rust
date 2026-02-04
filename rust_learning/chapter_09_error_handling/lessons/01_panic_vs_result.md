# Lesson 1: Panic vs Result

## 🚨 Unrecoverable Errors (Panic)
The program cannot continue.
- Index out of bounds
- Out of memory

```rust
fn get_element(arr: &[i32], index: usize) -> i32 {
    if index >= arr.len() {
        panic!("Index out of bounds!");
    }
    arr[index]
}
```

## ✅ Recoverable Errors (Result)
Something failed, but we can handle it.
- File not found
- Invalid user input

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

## 🎯 DSA Context
When implementing a Stack:
- `pop()` on an empty stack.
- Should it **Panic**? Or return **Option/Result**?

**Rust way:** Return `Option<T>`.
- `Some(val)` if success.
- `None` if empty.
- Don't crash the program just because the stack is empty!
