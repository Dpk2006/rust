# Lesson 3: Designing Data Structures (The 'Node')

## 🎯 The Building Block
Most complex data structures (Linked Lists, Trees, Graphs) are built using **Nodes**.

A struct is perfect for this!

```rust
struct Node {
    value: i32,
    // We need 'Option' because there might not be a next node
    // We need 'Box' because the struct can't contain itself directly (infinite size)
    next: Option<Box<Node>>, 
}
```

## 📝 Recursive Structs
This is a key DSA concept. A struct that contains... itself?

Rust needs to know the exact size of a struct at compile time.
- A `Node` containing a `Node` is infinite. ❌
- A `Node` containing a `Box` (pointer) is fixed size. ✅

```rust
fn main() {
    let node3 = Box::new(Node { value: 3, next: None });
    let node2 = Box::new(Node { value: 2, next: Some(node3) });
    let node1 = Node { value: 1, next: Some(node2) };
    
    // We just built a simple Linked List!
    // 1 -> 2 -> 3 -> None
}
```

We will explore `Box` and `Option` deeper in later chapters, but this is how **Structs** enable DSA!
