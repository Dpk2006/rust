# Linked Lists - DSA Module

## 📚 What You'll Learn

- Singly Linked Lists
- Ownership & Borrowing in recursive structures
- Pointer manipulation
- Box<T> and Option<T>

---

## 🔗 Singly Linked List

**Features:**
- Dynamic size
- Efficient insertion/deletion at front (O(1))
- No random access (O(n) search)

### Example
```rust
use linked_lists::LinkedList;

let mut list = LinkedList::new();
list.push(1);
list.push(2);

assert_eq!(list.pop(), Some(2));
assert_eq!(list.pop(), Some(1));
```

---

## 🧪 Run Tests
```bash
cargo test
```

## 💻 Run Demo
```bash
cargo run --example list_demo
```

---

## 📝 Practice Problems

See [PROBLEMS.md](./PROBLEMS.md) for 12 practice problems including:
- Reversing a linked list
- Detecting cycles
- Merging sorted lists

See [SOLUTIONS.md](./SOLUTIONS.md) for detailed solutions with Rust ownership explanations.

---

**Next:** Check [Stacks & Queues](../stacks_queues/)
