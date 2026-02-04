# Lesson 1: Using Box<T> to Point to Data on the Heap

## 🎯 What is Box<T>?
A smart pointer that allocates data on the heap.

```rust
let b = Box::new(5);
println!("b = {}", b);
```

## 📦 When to Use Box<T>

### 1. Type with Unknown Size at Compile Time
**Recursive types** need Box:
```rust
// ❌ This doesn't compile (infinite size)
// enum List {
//     Cons(i32, List),
//     Nil,
// }

// ✅ This works (Box has known size)
enum List {
    Cons(i32, Box<List>),
    Nil,
}

use List::{Cons, Nil};

fn main() {
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
}
```

### 2. Transfer Ownership of Large Data
```rust
let large_data = Box::new([0; 1000000]);  // 1 million items on heap
// Passing box is cheap (just a pointer), not copying all data
```

### 3. Trait Objects
```rust
trait Draw {
    fn draw(&self);
}

let shapes: Vec<Box<dyn Draw>> = vec![
    Box::new(Circle { radius: 5 }),
    Box::new(Rectangle { width: 10, height: 20 }),
];
```

## 🧠 Memory Layout
```rust
let x = 5;           // Stack: 5
let y = Box::new(5); // Stack: pointer → Heap: 5
```

## 🗑️ Automatic Cleanup
When Box goes out of scope, both the pointer (stack) and data (heap) are freed automatically!
