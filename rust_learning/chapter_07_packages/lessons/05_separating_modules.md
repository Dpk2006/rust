# Lesson 5: Separating Modules into Different Files

## 🎯 File Structure
As your codebase grows, split modules into files.

### Before (All in lib.rs)
```rust
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}
```

### After (Separate Files)

**src/lib.rs:**
```rust
mod front_of_house;  // Looks for src/front_of_house.rs

pub use crate::front_of_house::hosting;
```

**src/front_of_house.rs:**
```rust
pub mod hosting;  // Looks for src/front_of_house/hosting.rs
```

**src/front_of_house/hosting.rs:**
```rust
pub fn add_to_waitlist() {}
```

## 📂 Directory Structure
```
src/
├── lib.rs
├── front_of_house.rs
└── front_of_house/
    └── hosting.rs
```

**Older Style (still works):**
```
src/
├── lib.rs
└── front_of_house/
    ├── mod.rs  (instead of front_of_house.rs)
    └── hosting.rs
```
