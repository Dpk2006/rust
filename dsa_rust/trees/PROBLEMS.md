# Binary Search Trees - Practice Problems

## 🎯 Easy Problems (1-5)

### Problem 1: Search in BST
**Difficulty:** Easy  
**Time Complexity:** O(h)

**Problem:**
Given the root of a BST and a value, return the node containing that value (or null).

**Example:**
```
Input: root = [4,2,7,1,3], val = 2
Output: [2,1,3]
```

---

### Problem 2: Validate BST
**Difficulty:** Medium  
**Time Complexity:** O(n)

**Problem:**
Determine if a binary tree is a valid binary search tree.

**Hints:**
- Left subtree nodes < Node
- Right subtree nodes > Node
- Check recursively with min/max bounds

---

### Problem 3: Range Sum of BST
**Difficulty:** Easy  
**Time Complexity:** O(n)

**Problem:**
Sum of values of all nodes with value in range `[low, high]`.

**Example:**
```
Input: root = [10,5,15,3,7,null,18], low = 7, high = 15
Output: 32 (7 + 10 + 15)
```

---

### Problem 4: Convert Sorted Array to BST
**Difficulty:** Easy  
**Time Complexity:** O(n)

**Problem:**
Convert sorted integer array to a height-balanced BST.

**Hints:**
- Pick middle element as root
- Recursively build left/right subtrees

---

### Problem 5: Lowest Common Ancestor (LCA)
**Difficulty:** Easy  
**Time Complexity:** O(h)

**Problem:**
Find LCA of two nodes `p` and `q` in a BST.

**Hints:**
- If p, q < root, go left
- If p, q > root, go right
- Else, root is split point (LCA)

---

## 🔥 Medium Problems (6-10)

### Problem 6: Kth Smallest Element
**Difficulty:** Medium  
**Time Complexity:** O(h + k)

**Problem:**
Find the kth smallest value in a BST.

**Hints:**
- In-order traversal visits nodes in sorted order
- Stop at kth node

---

### Problem 7: Delete Node in BST
**Difficulty:** Medium  
**Time Complexity:** O(h)

**Problem:**
Delete a node key and return the new root.

**Cases:**
1. Node is leaf: delete
2. One child: replace with child
3. Two children: replace with in-order successor

---

### Problem 8: Construct BST from Preorder Traversal
**Difficulty:** Medium  
**Time Complexity:** O(n)

**Problem:**
Return the root of a BST given its preorder traversal.

**Example:**
```
Input: [8,5,1,7,10,12]
Output: [8,5,10,1,7,null,12]
```

---

### Problem 9: Binary Tree Level Order Traversal
**Difficulty:** Medium  
**Time Complexity:** O(n)

**Problem:**
Return level order traversal of nodes (i.e., from left to right, level by level).

**Hints:**
- Use a Queue (BFS)

---

### Problem 10: Serialize and Deserialize BST
**Difficulty:** Medium  
**Time Complexity:** O(n)

**Problem:**
Design algorithm to serialize BST to string and deserialize back to tree.

---

## 💪 Hard Problems (11-13)

### Problem 11: Unique BSTs
**Difficulty:** Medium  
**Time Complexity:** O(n²) or O(n) math

**Problem:**
Given n, how many structurally unique BSTs store values 1 to n?

**Hints:**
- Dynamic Programming (Catalan numbers)

---

### Problem 12: Recover Binary Search Tree
**Difficulty:** Medium-Hard  
**Time Complexity:** O(n)

**Problem:**
Two elements of a BST are swapped by mistake. Recover the tree without changing its structure.

**Hints:**
- In-order traversal should be sorted
- Find the two nodes violating order

---

### Problem 13: Largest BST Subtree
**Difficulty:** Medium  
**Time Complexity:** O(n)

**Problem:**
Find the largest subtree which is a Binary Search Tree.

---

## 📝 Conceptual Questions

1. **BST vs Binary Tree:** What's the difference?
2. **Complexity:** Why is BST search O(log n) best case but O(n) worst case?
3. **Balancing:** Name two self-balancing BST algorithms.
4. **Traversal:** Which traversal gives sorted order?

---

**Solutions:** See [SOLUTIONS.md](./SOLUTIONS.md)
