# Lesson 0: Project Setup

## 🎯 Goal
We will build a project called "My Restaurant" to learn modules.

## 🏗️ Create Helper Files
You need to see how files map to modules.

1. Create `src/front_of_house.rs`
2. Create `src/front_of_house/hosting.rs`

## 📂 The Module Tree
`lib.rs` is the root.

```rust
// lib.rs
mod front_of_house; // Looks for front_of_house.rs

pub use crate::front_of_house::hosting;

pub fn eat_at_restaurant() {
    hosting::add_to_waitlist();
}
```

This structure mimics a real library layout!
