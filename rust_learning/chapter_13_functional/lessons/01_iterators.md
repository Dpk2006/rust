# Lesson 8: Iterators

## 🔄 The Iterator Trait
In Rust, loops like `for x in v` use iterators.

```rust
pub trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}
```

## 🔨 Using Iterators
```rust
let v1 = vec![1, 2, 3];
let v1_iter = v1.iter(); // Immutable references

for val in v1_iter {
    println!("Got: {}", val);
}
```

## 🏭 Adaptors (Lazy!)
Methods like `map`, `filter` don't do anything until you **consume** the iterator (e.g., with `collect`).

```rust
let v1: Vec<i32> = vec![1, 2, 3];
let v2: Vec<_> = v1.iter().map(|x| x + 1).collect();
assert_eq!(v2, vec![2, 3, 4]);
```

## 🚀 Performance
Iterators are "Zero-Cost Abstractions". They compile down to the same (or better) machine code as a manual `for` loop.
Don't be afraid to use them!
