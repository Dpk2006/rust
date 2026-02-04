# Lesson 6: To panic! or Not to panic!

## 🎯 Guidelines

### Use `panic!` When:
1. **Examples/Prototypes**: `unwrap()` is fine for quick demos.
2. **Tests**: `assert!`, `unwrap()` make tests clear.
3. **Impossible States**: You have more info than compiler.
   ```rust
   let home: IpAddr = "127.0.0.1".parse().unwrap();  // We KNOW it's valid
   ```
4. **Contract Violations**: Bad input from caller.

---

### Use `Result` When:
1. **Expected Failures**: File not found, network timeout.
2. **Caller Should Decide**: Let them handle or propagate.
3. **Production Code**: Robustness matters.

---

## 🧠 Creating Custom Types for Validation
Instead of checking validity everywhere, encode it in the type!

**Bad:**
```rust
pub fn guess(value: i32) {
    if value < 1 || value > 100 {
        panic!("Guess must be between 1 and 100!");
    }
    // ... rest of logic
}
```

**Good:**
```rust
pub struct Guess {
    value: i32,
}

impl Guess {
    pub fn new(value: i32) -> Guess {
        if value < 1 || value > 100 {
            panic!("Guess must be between 1 and 100, got {}.", value);
        }
        Guess { value }
    }

    pub fn value(&self) -> i32 {
        self.value  // Guaranteed to be valid!
    }
}
```

Now, anywhere you see `Guess`, you **know** it's valid. The contract is enforced at creation!
