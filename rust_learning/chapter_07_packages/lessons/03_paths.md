# Lesson 3: Paths for Referring to Items

## 🎯 Absolute vs Relative Paths

### Absolute Path (from crate root)
```rust
crate::front_of_house::hosting::add_to_waitlist();
```

### Relative Path (from current module)
```rust
front_of_house::hosting::add_to_waitlist();
```

## 🔐 Privacy Boundaries
By default, everything is private within a module.
- Child modules can see parent items.
- Parents **cannot** see child items (unless `pub`).

```rust
mod front_of_house {
    pub mod hosting {  // pub allows external access
        pub fn add_to_waitlist() {}
    }
}
```

## 🏗️ Using `super`
Like `..` in file systems.
```rust
fn serve_order() {}

mod back_of_house {
    fn cook_order() {}
    
    fn fix_incorrect_order() {
        cook_order();
        super::serve_order();  // Go up one module
    }
}
```
