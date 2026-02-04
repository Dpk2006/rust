# Lesson 9: Refactoring for Scalability

## 🧹 The Separation of Concerns
Currently, our `main.rs` does everything. Bad!
We should move logic to `lib.rs` and `main.rs` should just:
1. Parse args.
2. Call lib.
3. Handle error exit codes.

## 🏭 Config Struct
Instead of passing 5 arguments to a function, group them.
```rust
pub struct Config {
    pub query: String,
    pub filename: String,
    pub case_sensitive: bool,
}

impl Config {
    pub fn new(args: &[String]) -> Result<Config, &'static str> {
        // Validation logic here
    }
}
```

## 🔄 Using Iterators for Args
`env::args()` returns an iterator. We can pass ownership directly!
```rust
impl Config {
    pub fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        args.next(); // skip program name
        let query = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a query string"),
        };
        // ...
    }
}
```
This avoids cloning strings (Efficiency!).
