# Lesson 1: Characteristics of Object-Oriented Languages

## 🎯 OOP in Rust?
Rust isn't purely OOP, but supports many OOP patterns.

### Encapsulation ✅
Hide implementation details:
```rust
pub struct AveragedCollection {
    list: Vec<i32>,        // Private
    average: f64,          // Private
}

impl AveragedCollection {
    pub fn add(&mut self, value: i32) {  // Public
        self.list.push(value);
        self.update_average();
    }

    pub fn average(&self) -> f64 {  // Public
        self.average
    }

    fn update_average(&mut self) {  // Private
        let total: i32 = self.list.iter().sum();
        self.average = total as f64 / self.list.len() as f64;
    }
}
```

Users can't bypass `update_average` - encapsulation enforced!

### Inheritance ❌
Rust doesn't have inheritance. Use:
- **Traits** for shared behavior
- **Composition** over inheritance

### Polymorphism ✅
Via trait objects (dynamic dispatch):
```rust
trait Draw {
    fn draw(&self);
}

let components: Vec<Box<dyn Draw>> = vec![
    Box::new(Button {}),
    Box::new(TextField {}),
];

for component in components {
    component.draw();  // Polymorphism!
}
```
