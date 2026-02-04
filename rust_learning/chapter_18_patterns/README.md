# Chapter 18: Patterns and Matching

## 🎯 What You'll Learn
- All places patterns can be used
- Refutable vs irrefutable patterns
- Pattern syntax
- Destructuring
- Ignoring values

## 📚 Lessons
1. **[All Pattern Locations](./lessons/01_pattern_locations.md)**
2. **[Refutability](./lessons/02_refutability.md)**
3. **[Pattern Syntax](./lessons/03_syntax.md)**

## 💡 Patterns Everywhere
```rust
// match arms
match x {
    1 => println!("one"),
    _ => println!("other"),
}

// if let
if let Some(x) = option {
    println!("{}", x);
}

// while let
while let Some(x) = stack.pop() {
    println!("{}", x);
}

// for loops
for (index, value) in vec.iter().enumerate() {
    println!("{}: {}", index, value);
}
```

**Next:** [Chapter 19: Advanced Features](../chapter_19_advanced/README.md)
