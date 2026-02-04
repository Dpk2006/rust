# Lesson 4: Developing with TDD (Test Driven Development)

## 🎯 Goal
Write the search logic. But first, **fail**.

## 1. Write a Failing Test
In `src/lib.rs`:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_result() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.";

        assert_eq!(vec!["safe, fast, productive."], search(query, contents));
    }
}
```

## 2. Write the Signature (Stub)
```rust
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    vec![]
}
```
Run `cargo test`. It fails (Empty vec != expected).

## 3. Implement Logic (Pass)
```rust
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut results = Vec::new();

    for line in contents.lines() {
        if line.contains(query) {
            results.push(line);
        }
    }

    results
}
```
Run `cargo test`. **Pass!** ✅
