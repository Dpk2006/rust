# Lesson 2: Arrays vs Vectors

## 🎯 Arrays: `[T; N]`
- Fixed size.
- Stack allocated (usually).
- Fast, but rigid.

## 🚀 Vectors: `Vec<T>`
- Growable size.
- Heap allocated.
- The default choice for lists of items.

## 🔨 Basic Operations
```rust
let mut v = Vec::new();

// Push (Add to end)
v.push(5);
v.push(6);
v.push(7);

// Access (Panics if out of bounds)
let third = &v[2]; 

// Safe Access (Returns Option)
match v.get(2) {
    Some(third) => println!("The third element is {}", third),
    None => println!("There is no third element."),
}
```

## 🔄 Iteration
```rust
for i in &v {
    println!("{}", i);
}

// Mutable iteration
for i in &mut v {
    *i += 50;
}
```
