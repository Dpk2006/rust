# Lesson 6: The `?` Operator Deep Dive

## 🔮 Propagation Magic
The `?` operator is syntactic sugar for a `match` expression that returns early on error.

```rust
// Long way
let f = File::open("hello.txt");
let mut f = match f {
    Ok(file) => file,
    Err(e) => return Err(e),
};

// With ?
let mut f = File::open("hello.txt")?;
```

## 🔄 Type Conversion (From Trait)
`?` does something special: it calls `From::from` on the error.
If you have a function returning `MyError`, and you call a function returning `io::Error`?:
- If you implemented `From<io::Error> for MyError`, the `?` automatically converts it!

```rust
fn read_username() -> Result<String, CustomError> {
    let mut f = File::open("config.dat")?; // Converts io::Error -> CustomError automatically!
    // ...
}
```

## 🚪 Main can return Result
```rust
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let f = File::open("hello.txt")?;
    Ok(())
}
```
This allows using `?` in `main`!
