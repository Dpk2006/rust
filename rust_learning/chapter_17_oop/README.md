# Chapter 17: Object-Oriented Programming Features

## 🎯 What You'll Learn
- Using trait objects
- Implementing OOP patterns
- Encapsulation in Rust
- State pattern
- When to use OOP vs functional

## 📚 Lessons
1. **[Characteristics of OOP](./lessons/01_oop_characteristics.md)**
2. **[Trait Objects](./lessons/02_trait_objects.md)**
3. **[Implementing State Pattern](./lessons/03_state_pattern.md)**

## 💡 Trait Objects
```rust
trait Draw {
    fn draw(&self);
}

let components: Vec<Box<dyn Draw>> = vec![
    Box::new(Button {}),
    Box::new(TextField {}),
];
```

**Next:** [Chapter 18: Patterns](../chapter_18_patterns/README.md)
