# Lesson 3: Refactoring to Modularity

## 🎯 Goal
`main.rs` is getting too big. Separation of concerns!
- **lib.rs:** Logic
- **main.rs:** Parsing & Routing

## 1. Create `Config` Struct
```rust
struct Config {
    query: String,
    filename: String,
}

impl Config {
    // Constructor
    fn new(args: &[String]) -> Config {
        let query = args[1].clone();
        let filename = args[2].clone();

        Config { query, filename }
    }
}
```

## 2. The `run` Function
Move logic out of main.
```rust
// in lib.rs
use std::fs;
use std::error::Error;

pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.filename)?;
    println!("With text:\n{}", contents);
    Ok(())
}
```

## 3. Updated `main.rs`
```rust
fn main() {
    let args: Vec<String> = env::args().collect();
    let config = Config::new(&args); // Clean!

    if let Err(e) = minigrep::run(config) {
        println!("Application error: {}", e);
        process::exit(1);
    }
}
```
