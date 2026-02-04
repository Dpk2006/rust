# Tress (BST) - DSA Module

## 📚 What You'll Learn

- Binary Search Tree (BST) properties
- Recursive operations
- Tree traversals (In-order, Pre-order, Post-order)
- Validating BSTs

---

## 🌲 Binary Search Tree

**Property:** For any node `N`:
- All values in Left Subtree < `N.value`
- All values in Right Subtree > `N.value`

**Time Complexity:**
- Search: O(log n) avg, O(n) worst
- Insert: O(log n) avg, O(n) worst
- Delete: O(log n) avg, O(n) worst

### Example
```rust
use trees::BST;

let mut bst = BST::new();
bst.insert(10);
bst.insert(5);
bst.insert(15);

assert!(bst.search(&5));
assert!(!bst.search(&20));
```

---

## 🧪 Run Tests
```bash
cargo test
```

## 💻 Run Demo
```bash
cargo run --example bst_demo
```

---

## 📝 Practice Problems

See [PROBLEMS.md](./PROBLEMS.md) for 13 practice problems including:
- Validating BSTs
- Lowest Common Ancestor
- Level Order Traversal

See [SOLUTIONS.md](./SOLUTIONS.md) for detailed solutions in Rust.

---

**Next:** Check [Graphs Module](../graphs/)
