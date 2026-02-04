# Lesson 3: Propagating Errors

## 🎯 The Old Way
Instead of handling errors where they occur, pass them up to the caller.

```rust
use std::fs::File;
use std::io::{self, Read};

fn read_username_from_file() -> Result<String, io::Error> {
    let f = File::open("username.txt");

    let mut f = match f {
        Ok(file) => file,
        Err(e) => return Err(e),  // Propagate error
    };

    let mut s = String::new();

    match f.read_to_string(&mut s) {
        Ok(_) => Ok(s),
        Err(e) => Err(e),  // Propagate error
    }
}
```

## 🚀 The `?` Operator Way
This is **exactly** equivalent to the above:

```rust
fn read_username_from_file() -> Result<String, io::Error> {
    let mut f = File::open("username.txt")?;
    let mut s = String::new();
    f.read_to_string(&mut s)?;
    Ok(s)
}
```

Even shorter with chaining:
```rust
fn read_username_from_file() -> Result<String, io::Error> {
    let mut s = String::new();
    File::open("username.txt")?.read_to_string(&mut s)?;
    Ok(s)
}
```

## ⚙️ How `?` Works
If the value is:
- `Ok(v)`: unwraps and continues
- `Err(e)`: `return Err(From::from(e))` immediately

**Requirement:** Can only use `?` in functions that return `Result` or `Option`.
