# Lesson 5: RefCell<T> and Interior Mutability

## 🎯 The Problem
`Rc<T>` gives multiple owners but is immutable. What if we need to mutate?

## 🔓 Interior Mutability Pattern
Mutate data even when there are immutable references.

**Borrow rules enforced at RUNTIME instead of compile time.**

```rust
use std::cell::RefCell;

let x = RefCell::new(5);

*x.borrow_mut() += 1;  // Mutable borrow (checked at runtime)

println!("{}", x.borrow());  // Immutable borrow
```

## ⚠️ Runtime Checks
```rust
let x = RefCell::new(5);

let a = x.borrow_mut();  // First mutable borrow: OK
let b = x.borrow_mut();  // ❌ PANIC at runtime!
```

## 🔗 Combining Rc<T> and RefCell<T>
Multiple owners + mutability!

```rust
use std::rc::Rc;
use std::cell::RefCell;

#[derive(Debug)]
enum List {
    Cons(Rc<RefCell<i32>>, Rc<List>),
    Nil,
}

use List::{Cons, Nil};

fn main() {
    let value = Rc::new(RefCell::new(5));

    let a = Rc::new(Cons(Rc::clone(&value), Rc::new(Nil)));
    let b = Cons(Rc::new(RefCell::new(3)), Rc::clone(&a));
    let c = Cons(Rc::new(RefCell::new(4)), Rc::clone(&a));

    *value.borrow_mut() += 10;  // Mutate through multiple owners!

    println!("a = {:?}", a);  // Value changed to 15
    println!("b = {:?}", b);
    println!("c = {:?}", c);
}
```

## 📊 Comparison

| Type | Ownership | Mutability | Check Time |
|------|-----------|------------|------------|
| `Box<T>` | Single | Mutable | Compile |
| `Rc<T>` | Multiple | Immutable | Compile |
| `RefCell<T>` | Single | Interior mut | **Runtime** |
| `Rc<RefCell<T>>` | Multiple | Mutable | Runtime |

## 🎯 When to Use
- Mock objects in tests
- Complex data structures (graphs, trees)
- When you KNOW the code is correct but compiler can't verify
