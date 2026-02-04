# Lesson 2: Closures - Capturing the Environment

## 🎯 What Are Closures?
Anonymous functions that can capture values from their surrounding scope.

```rust
let x = 4;
let equal_to_x = |z| z == x;  // Closure captures x

let y = 4;
assert!(equal_to_x(y));
```

## 📦 Three Ways to Capture

### 1. Borrowing Immutably (`Fn`)
```rust
let list = vec![1, 2, 3];
let only_borrows = || println!("list: {:?}", list);

only_borrows();
println!("Can still use list: {:?}", list);  // ✅ Works
```

### 2. Borrowing Mutably (`FnMut`)
```rust
let mut list = vec![1, 2, 3];
let mut borrows_mutably = || list.push(7);

borrows_mutably();
// println!("{:?}", list);  // ❌ Can't borrow while mutable borrow exists
```

### 3. Taking Ownership (`FnOnce`)
```rust
let list = vec![1, 2, 3];
let consumes = move || {
    println!("list: {:?}", list);
    // list is moved into closure
};

consumes();
// println!("{:?}", list);  // ❌ Error: value moved
```

## 🔑 The `move` Keyword
Force closure to take ownership.

```rust
use std::thread;

let list = vec![1, 2, 3];

thread::spawn(move || {
    println!("From thread: {:?}", list);
}).join().unwrap();

// println!("{:?}", list);  // ❌ list was moved
```

**Why?** Thread might outlive the scope where `list` was created!
