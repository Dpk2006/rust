# Lesson 2: Trait Objects for Polymorphism

## 🎯 The Problem
Different types implementing same trait, stored together.

```rust
trait Draw {
    fn draw(&self);
}

struct Button { /* ... */ }
struct TextField { /* ... */ }

impl Draw for Button { fn draw(&self) { /* ... */ } }
impl Draw for TextField { fn draw(&self) { /* ... */ } }
```

## 📦 Solution: Trait Objects
```rust
let screen_components: Vec<Box<dyn Draw>> = vec![
    Box::new(Button { /* ... */ }),
    Box::new(TextField { /* ... */ }),
];

for component in screen_components {
    component.draw();  // Dynamic dispatch!
}
```

## ⚖️ Static vs Dynamic Dispatch

**Static (Generics):**
```rust
fn draw<T: Draw>(item: &T) {
    item.draw();  // Compiler knows exact type
}
```
- Monomorphization
- Fast (no runtime cost)
- Code bloat

**Dynamic (Trait Objects):**
```rust
fn draw(item: &dyn Draw) {
    item.draw();  // Runtime lookup via vtable
}
```
- Single function
- Small overhead (pointer indirection)
- Flexible

## 🚫 Object Safety
Not all traits can be trait objects:

```rust
trait Clone {
    fn clone(&self) -> Self;  // ❌ Returns Self (unknown size)
}

// Can't do: Box<dyn Clone>
```

**Rules:**
- Return type can't be `Self`
- No generic type parameters

