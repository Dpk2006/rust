# Lesson 5: Environment Variables

## 🎯 Goal
Make search case-insensitive via `CASE_INSENSITIVE=1 cargo run ...`.

## 1. New Test
```rust
#[test]
fn case_insensitive() {
    let query = "rUsT";
    let contents = "\
Rust:
safe, fast, productive.
Trust me.";

    assert_eq!(
        vec!["Rust:", "Trust me."],
        search_case_insensitive(query, contents)
    );
}
```

## 2. Implementation
Lower-case everything before checking `contains`.

## 3. Checking Env Var
In `Config::new`:
```rust
use std::env;

let case_sensitive = env::var("CASE_INSENSITIVE").is_err();
// is_err() return true if var is NOT set (so default sensitive)
```

Now you can control behavior without changing code arguments!
