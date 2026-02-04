# Lesson 2: Modules for Algorithms

## 📁 Why Modules?
Imagine writing all your code in one file. Nightmare!
Modules let us organize code.

```rust
mod sorting {
    pub fn bubble_sort() { ... }
    pub fn merge_sort() { ... }
}

mod searching {
    pub fn binary_search() { ... }
}
```

## 🌲 Module Tree
```
crate
 ├── sorting
 │   ├── bubble_sort
 │   └── merge_sort
 └── searching
     └── binary_search
```

## 🔑 Controlling Visibility
By default, everything is **private**.
You must use `pub` to make algorithms accessible.

```rust
mod math {
    fn secret_formula() {} // Private
    pub fn add(a: i32, b: i32) {} // Public
}

fn main() {
    math::add(1, 2); // ✅
    // math::secret_formula(); // ❌ Error
}
```
