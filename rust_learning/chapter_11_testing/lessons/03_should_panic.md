# Lesson 3: Testing for Panics

## 🎯 The `#[should_panic]` Attribute
Some code should panic on invalid input. Test that!

```rust
pub struct Guess {
    value: i32,
}

impl Guess {
    pub fn new(value: i32) -> Guess {
        if value < 1 || value > 100 {
            panic!("Guess value must be between 1 and 100, got {}.", value);
        }
        Guess { value }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic]
    fn greater_than_100() {
        Guess::new(200);
    }
}
```

## 🎯 Checking Panic Message
Make sure it panics for the right reason!

```rust
#[test]
#[should_panic(expected = "Guess value must be between 1 and 100")]
fn greater_than_100() {
    Guess::new(200);
}
```

The `expected` parameter checks that the panic message **contains** that substring.

## ⚠️ Common Gotcha
If the function panics for a different reason, the test still passes! Be specific with `expected`.
