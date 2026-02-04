# Binary Search Tree Theory

## 📚 Overview
A Binary Search Tree (BST) is a binary tree where for each node:
- Left subtree contains only nodes with values **less than** the node's value
- Right subtree contains only nodes with values **greater than** the node's value
- Both subtrees are also BSTs

## 🌳 Structure
```
        8
       / \
      3   10
     / \    \
    1   6   14
       / \   /
      4   7 13
```

## ⏱️ Time Complexity

| Operation | Average | Worst (Unbalanced) | Balanced (AVL/Red-Black) |
|-----------|---------|-------------------|--------------------------|
| Search | O(log n) | O(n) | O(log n) |
| Insert | O(log n) | O(n) | O(log n) |
| Delete | O(log n) | O(n) | O(log n) |
| Min/Max | O(log n) | O(n) | O(log n) |
| Traversal | O(n) | O(n) | O(n) |

**Worst case:** Skewed tree (essentially a linked list)
```
1
 \
  2
   \
    3
     \
      4
```

## 💾 Space Complexity
- Storage: O(n) for n nodes
- Recursion depth: O(log n) average, O(n) worst

## 🎯 Common Patterns

### 1. Recursive Traversal
```rust
fn inorder(node: &Option<Box<TreeNode>>) {
    if let Some(n) = node {
        inorder(&n.left);
        println!("{}", n.val);
        inorder(&n.right);
    }
}
```

**Traversal Types:**
- **Inorder (Left, Root, Right)**: Sorted order for BST
- **Preorder (Root, Left, Right)**: Copy tree, expression tree
- **Postorder (Left, Right, Root)**: Delete tree, evaluate expression
- **Level-order (BFS)**: Level by level

### 2. Validation
```rust
fn is_valid_bst(root: &Option<Box<TreeNode>>, min: i64, max: i64) -> bool {
    match root {
        None => true,
        Some(node) => {
            let val = node.val as i64;
            val > min && val < max &&
            is_valid_bst(&node.left, min, val) &&
            is_valid_bst(&node.right, val, max)
        }
    }
}
```

### 3. Lowest Common Ancestor (LCA)
```rust
fn lca(root: Option<Box<TreeNode>>, p: i32, q: i32) -> Option<Box<TreeNode>> {
    match root {
        None => None,
        Some(node) => {
            if p < node.val && q < node.val {
                lca(node.left, p, q)
            } else if p > node.val && q > node.val {
                lca(node.right, p, q)
            } else {
                Some(node)
            }
        }
    }
}
```

### 4. Successor/Predecessor
**Inorder Successor:** Smallest value greater than target
- If right child exists: leftmost node in right subtree
- Else: ancestor where we took right turn

## 🚀 Optimization Tips

1. **Iterative > Recursive:** Saves stack space
2. **Morris Traversal:** O(1) space inorder traversal
3. **Balance trees:** Use AVL or Red-Black for guaranteed O(log n)
4. **Cache results:** For repeated queries

## 🎓 When to Use

**Use BST when:**
- Need sorted order iteration
- Frequent insertions/deletions with searches
- Range queries needed
- Priority queue with updates

**Don't use when:**
- Only need min/max (use heap)
- No order required (use hash table)
- Worst-case guarantees needed (use balanced tree)

## 🌟 Variants

1. **AVL Tree:** Self-balancing, stricter balance
2. **Red-Black Tree:** Self-balancing, looser balance, faster insert/delete
3. **B-Tree:** Multiple children, used in databases
4. **Trie:** String-specific tree

## Common Interview Problems
1. Validate BST
2. Lowest Common Ancestor
3. Kth Smallest Element
4. Inorder Successor
5. Convert Sorted Array to BST
6. Serialize/Deserialize BST
7. Range Sum Query
8. Delete Node in BST
9. Trim BST
10. Construct BST from Preorder

## Key Insights
- Inorder traversal of BST gives sorted array
- BST property enables binary search
- Balance crucial for performance
- Deletion has 3 cases (0, 1, 2 children)
- Many problems use recursion beautifully
