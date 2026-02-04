# Lesson 4: Option in Data Structures

## 🎯 The Null Problem
In basic DSA (like in C or Java), you check `if (node.next == null)`.
In Rust, we don't have `null`. We have `Option`.

## 🌳 Binary Tree Node
Enums and Option work together perfectly for Trees.

```rust
// A tree is EITHER Key+Children OR Empty
enum BinaryTree {
    Empty,
    NonEmpty(Box<TreeNode>),
}

struct TreeNode {
    val: i32,
    left: BinaryTree,
    right: BinaryTree,
}
```

## 🔄 Using Option for "Not Found"
When implementing an algorithm like **Search**, what do you return if it fails?

**Bad (Magic Numbers):**
```rust
fn find_index(arr: &[i32], target: i32) -> i32 {
    // ...
    return -1; // -1 means not found? confusing.
}
```

**Good (Enums):**
```rust
fn find_index(arr: &[i32], target: i32) -> Option<usize> {
    for (i, &num) in arr.iter().enumerate() {
        if num == target {
            return Some(i);
        }
    }
    None // Explicit text "Nothing"
}
```
