# Lesson 4: The `?` Operator in Detail

## 🎯 Basic Usage
```rust
let f = File::open("hello.txt")?;  // Returns Err early if file doesn't exist
```

## 🔄 Works with Option Too
```rust
fn last_char_of_first_line(text: &str) -> Option<char> {
    text.lines().next()?.chars().last()
}
```
If `next()` returns `None`, the function returns `None` immediately.

## 🏗️ Error Conversion
The `?` operator calls `From::from` on the error type.

```rust
// If you have custom error type
#[derive(Debug)]
struct MyError;

impl From<std::io::Error> for MyError {
    fn from(_: std::io::Error) -> MyError {
        MyError
    }
}

fn my_function() -> Result<(), MyError> {
    let f = File::open("file.txt")?;  // io::Error automatically converted!
    Ok(())
}
```

## ⚠️ Where You Can't Use `?`
```rust
fn main() {
    let f = File::open("hello.txt")?;  // ❌ Error: main doesn't return Result
}
```

**Fix:** Make main return `Result`:
```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let f = File::open("hello.txt")?;  // ✅ Works!
    Ok(())
}
```
