# Lesson 6: Standard Error (stderr)

## 🎯 Goal
Separate actual output from error messages.

## 📖 stdout vs stderr
- `println!` goes to standard output.
- `eprintln!` goes to standard error.

If you run:
`cargo run > output.txt`

You want errors to still appear on screen, not in the file!

## 🛠️ Implementation
In `main.rs`:

```rust
if args.len() < 3 {
    eprintln!("Problem parsing arguments: not enough args");
    process::exit(1);
}
```

Now your CLI tool behaves like a professional Unix tool!
