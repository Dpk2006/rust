# Lesson 6: Reference Cycles Can Leak Memory

## ⚠️ The Problem
`Rc<T>` + `RefCell<T>` can create reference cycles → memory leak!

```rust
use std::rc::Rc;
use std::cell::RefCell;

#[derive(Debug)]
enum List {
    Cons(i32, RefCell<Rc<List>>),
    Nil,
}

use List::{Cons, Nil};

impl List {
    fn tail(&self) -> Option<&RefCell<Rc<List>>> {
        match self {
            Cons(_, item) => Some(item),
            Nil => None,
        }
    }
}

fn main() {
    let a = Rc::new(Cons(5, RefCell::new(Rc::new(Nil))));
    let b = Rc::new(Cons(10, RefCell::new(Rc::clone(&a))));

    if let Some(link) = a.tail() {
        *link.borrow_mut() = Rc::clone(&b);  // Cycle: a -> b -> a
    }

    // a and b will never be deallocated!
}
```

## 🔧 Solution: Weak<T>
`Weak<T>` doesn't increment reference count.

```rust
use std::rc::{Rc, Weak};
use std::cell::RefCell;

#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,  // Weak reference!
    children: RefCell<Vec<Rc<Node>>>,
}

fn main() {
    let leaf = Rc::new(Node {
        value: 3,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });

    let branch = Rc::new(Node {
        value: 5,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![Rc::clone(&leaf)]),
    });

    *leaf.parent.borrow_mut() = Rc::downgrade(&branch);  // Create weak reference

    // No cycle! branch will be dropped when Rc count hits 0
}
```

## 📊 Rc vs Weak
- `Rc::clone`: Increments strong count
- `Rc::downgrade`: Creates `Weak<T>` (no count increment)
- `Weak::upgrade`: Returns `Option<Rc<T>>`

**Rule:** Use `Weak<T>` for parent pointers in trees to avoid cycles!
