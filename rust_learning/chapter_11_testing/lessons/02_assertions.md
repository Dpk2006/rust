# Lesson 2: Testing Assertions

## 🎯 The `assert!` Macro
Checks that a boolean is true.
```rust
#[test]
fn it_works() {
    assert!(2 + 2 == 4);
}
```

## 📊 `assert_eq!` and `assert_ne!`
Compare values for equality/inequality.
```rust
#[test]
fn test_addition() {
    assert_eq!(2 + 2, 4);
    assert_ne!(2 + 2, 5);
}
```

**Custom messages:**
```rust
#[test]
fn greeting_contains_name() {
    let result = greeting("Carol");
    assert!(
        result.contains("Carol"),
        "Greeting did not contain name, value was `{}`",
        result
    );
}
```

## ⚠️ `#[should_panic]`
Test that code panics as expected.
```rust
#[test]
#[should_panic]
fn greater_than_100() {
    Guess::new(200);  // Should panic!
}
```

**With expected message:**
```rust
#[test]
#[should_panic(expected = "Guess value must be less than or equal to 100")]
fn greater_than_100() {
    Guess::new(200);
}
```

## ✅ Using `Result<T, E>` in Tests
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

This allows using `?` in tests!
