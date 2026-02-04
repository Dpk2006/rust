# Chapter 11: Writing Automated Tests

## 🎯 What You'll Learn
- How to write tests
- `assert!`, `assert_eq!`, `assert_ne!` macros
- `#[test]` attribute
- `#[should_panic]` for testing panics
- `Result<T, E>` in tests
- Integration tests
- Test organization

## 📚 Lessons
1. **[How to Write Tests](./lessons/01_writing_tests.md)**
2. **[Assert Macros](./lessons/02_assertions.md)**
3. **[should_panic](./lessons/03_should_panic.md)**
4. **[Result in Tests](./lessons/04_result_tests.md)**
5. **[Integration Tests](./lessons/05_integration_tests.md)**
6. **[Test Organization](./lessons/06_organization.md)**

## 💡 Example

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn it_works() {
        assert_eq!(2 + 2, 4);
    }
    
    #[test]
    #[should_panic]
    fn it_panics() {
        panic!("This test passes!");
    }
}
```

**Run tests:**
```bash
cargo test
```

**Next:** [Chapter 12: I/O Project](../chapter_12_io_project/README.md)
