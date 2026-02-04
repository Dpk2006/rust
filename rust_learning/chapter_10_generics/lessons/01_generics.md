# Lesson 1: Generic Data Types

## 🎯 What are Generics?

Write code that works with multiple types!

```rust
// Without generics - need separate functions
fn largest_i32(list: &[i32]) -> i32 { /* ... */ }
fn largest_char(list: &[char]) -> char { /* ... */ }

// With generics - one function for all!
fn largest<T: PartialOrd>(list: &[T]) -> &T { /* ... */ }
```

---

## 📖 Generic Functions

```rust
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    
    largest
}

fn main() {
    let numbers = vec![34, 50, 25, 100, 65];
    println!("Largest: {}", largest(&numbers));
    
    let chars = vec!['y', 'm', 'a', 'q'];
    println!("Largest: {}", largest(&chars));
}
```

**`<T: PartialOrd>`** - T must implement PartialOrd trait

---

## 🎯 Generic Structs

```rust
struct Point<T> {
    x: T,
    y: T,
}

fn main() {
    let integer_point = Point { x: 5, y: 10 };
    let float_point = Point { x: 1.0, y: 4.0 };
}
```

### Multiple Type Parameters

```rust
struct Point<T, U> {
    x: T,
    y: U,
}

fn main() {
    let mixed = Point { x: 5, y: 4.0 };  // i32 and f64
}
```

---

## 📦 Generic Enums

You've been using these!

```rust
enum Option<T> {
    Some(T),
    None,
}

enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

---

## 🔧 Generic Methods

```rust
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

// Method only for specific type
impl Point<f32> {
    fn distance_from_origin(&self) -> f32 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}
```

---

## ⚡ Performance

**Zero-cost abstraction!**

Generics are compiled to specific types (monomorphization):

```rust
// You write:
let integer = Some(5);
let float = Some(5.0);

// Compiler generates:
enum Option_i32 { Some(i32), None }
enum Option_f64 { Some(f64), None}
```

No runtime cost!

**Next:** [Traits](./02_traits.md)
