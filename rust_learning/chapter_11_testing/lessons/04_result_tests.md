# Lesson 4: Using Result in Tests

## 🎯 Tests that Return Result
Instead of panicking, return `Err` for failure.

```rust
#[test]
fn it_works() -> Result<(), String> {
    if 2 + 2 == 4 {
        Ok(())
    } else {
        Err(String::from("two plus two does not equal four"))
    }
}
```

## ✅ Benefits
1. **Use `?` operator** in tests.
2. **Better for** integration tests with I/O.

```rust
#[test]
fn test_file_processing() -> Result<(), Box<dyn std::error::Error>> {
    let contents = std::fs::read_to_string("test.txt")?;
    assert!(contents.contains("expected"));
    Ok(())
}
```

## ⚠️ Note
You **cannot** use `#[should_panic]` with `Result` return type. Choose one or the other.
