# Lesson 2: Method Syntax

## 🎯 Defining Methods
Methods are functions defined within the context of a struct (or enum).
They always start with `self` as the first parameter.

```rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}
```

## 🔍 The `&self` Parameter
- `&self`: Short for `self: &Self`. We borrow the instance immutably. (Most common)
- `&mut self`: We borrow mutably. (To change fields)
- `self`: We take ownership. (Rare, usually transforms `self` into something else)

## 🛠️ Associated Functions (Static Methods)
Defined in `impl` but don't take `self`. Often used for constructors.
```rust
impl Rectangle {
    fn square(size: u32) -> Rectangle {
        Rectangle {
            width: size,
            height: size,
        }
    }
}

// Usage
let sq = Rectangle::square(3);
```
