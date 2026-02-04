# Lesson 7: Insane Extensions (Challenge Mode)

## 😈 Want to go further?
You have a working `grep`. Now make it professional.

## 1. Line Numbers
Modify `search` to return the line number too.
**Hint:** Use `.enumerate()` on the iterator.
```rust
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<(usize, &'a str)>
```

## 2. Colored Output
Make the matching word **RED**.
**Hint:** You can print ANSI escape codes.
```rust
println!("Found: {} \x1b[31m{}\x1b[0m {}", prefix, query, suffix);
```

## 3. Multiple Files
Allow `cargo run -- query file1.txt file2.txt file3.txt`.
**Hint:** `args` will have length > 3. Loop through them!

## 4. Regex Support
Real `grep` supports Regex.
**Challenge:** Use the `regex` crate to allow patterns like `^Start` or `end$`.

## 5. Memory Map (mmap)
For huge files, reading the whole string into memory (`fs::read_to_string`) is slow and memory-heavy.
**Hard Challenge:** Use the `memmap2` crate to search the file without loading it all at once!
