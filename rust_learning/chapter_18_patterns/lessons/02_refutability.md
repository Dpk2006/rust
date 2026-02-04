# Lesson 2: Refutability - Whether a Pattern Might Fail

## 🎯 Two Types

### Irrefutable Patterns
**Always match** - can't fail.

```rust
let x = 5;  // Irrefutable: x always matches

fn foo(x: i32) {}  // Parameter patterns are irrefutable
```

### Refutable Patterns
**Can fail to match**.

```rust
if let Some(x) = some_option {  // Refutable: might be None
    println!("{}", x);
}

match value {
    Some(x) => println!("{}", x),  // Refutable
    None => (),
}
```

## ⚠️ Common Errors

```rust
// ❌ Error: refutable pattern in let
let Some(x) = some_option;
```

```rust
// ✅ Fix: use if let
if let Some(x) = some_option {
    println!("{}", x);
}
```

```rust
// ❌ Warning: irrefutable pattern in if let
if let x = 5 {  // x always matches!
    println!("{}", x);
}
```

```rust
// ✅ Fix: just use let
let x = 5;
```

## 🎯 Rule
- **let, for, fn parameters**: Need irrefutable patterns
- **if let, while let**: Can use refutable patterns
- **match**: Can use both (but all arms together must be exhaustive)
