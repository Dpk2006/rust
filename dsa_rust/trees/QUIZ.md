# Binary Search Trees Quiz

## Questions 1-20

### Basics (1-5)

**Q1:** In a BST, left child is?
- A) Less than parent
- B) Greater than parent
- C) Equal to parent
- D) No rule

**Q2:** Inorder traversal of BST gives?
- A) Sorted sequence
- B) Random order
- C) Reverse sorted
- D) Level order

**Q3:** Average search time in balanced BST?
- A) O(log n)
- B) O(n)
- C) O(1)
- D) O(n²)

**Q4:** Worst case search in unbalanced BST?
- A) O(n) - skewed tree
- B) O(log n)
- C) O(1)
- D) O(n²)

**Q5:** Which traversal visits root first?
- A) Preorder
- B) Inorder
- C) Postorder
- D) Level-order

### Operations (6-10)

**Q6:** Finding minimum in BST?
- A) Leftmost node
- B) Rightmost node
- C) Root
- D) Any leaf

**Q7:** Deleting node with 2 children?
- A) Replace with inorder successor/predecessor
- B) Just remove it
- C) Impossible
- D) Remove both children

**Q8:** Inserting into BST - where?
- A) Leaf position maintaining BST property
- B) Always left
- C) Always right
- D) Random position

**Q9:** Checking if tree is BST?
- A) Verify all nodes satisfy BST property with range
- B) Check only immediate children
- C) Impossible to check
- D) Compare root with all nodes

**Q10:** Inorder successor of node?
- A) Smallest in right subtree OR first ancestor from left
- B) Largest in left subtree
- C) Parent node
- D) Right child

### Complexity (11-15)

**Q11:** Space complexity of recursive inorder?
- A) O(h) for call stack, h = height
- B) O(1)
- C) O(n²)
- D) O(log n) always

**Q12:** Building BST from sorted array?
- A) O(n) time choosing middle as root
- B) O(n log n)
- C) O(n²)
- D) Impossible

**Q13:** Range sum query in BST?
- A) O(k + log n), k = nodes in range
- B) Always O(n)
- C) O(log n)
- D) O(1)

**Q14:** Morris traversal space?
- A) O(1) using threading
- B) O(n)
- C) O(log n)
- D) O(h)

**Q15:** Finding kth smallest element?
- A) O(h + k) with inorder
- B) O(n) always
- C) O(1)
- D) O(n²)

### Advanced (16-20)

**Q16:** Lowest Common Ancestor in BST?
- A) O(h) using BST property
- B) O(n) always
- C) O(n²)
- D) Impossible

**Q17:** Validating BST - what to track?
- A) Min and max range for each node
- B) Only parent value
- C) Nothing special
- D) Impossible

**Q18:** Balancing factor in AVL tree?
- A) |height(left) - height(right)| ≤ 1
- B) Must be exactly 0
- C) No constraint
- D) ≤ 2

**Q19:** Red-Black tree guarantees?
- A) O(log n) operations
- B) O(n) operations
- C) Perfect balance
- D) No guarantees

**Q20:** When NOT to use BST?
- A) Only need min/max (use heap)
- B) Need sorted iteration
- C) Dynamic insertions/deletions
- D) Range queries

---

<details>
<summary><b>Answers</b></summary>

1. **A** - Less than parent
2. **A** - Sorted sequence
3. **A** - O(log n)
4. **A** - O(n) skewed tree
5. **A** - Preorder
6. **A** - Leftmost node
7. **A** - Replace with successor/predecessor
8. **A** - Leaf position maintaining BST
9. **A** - Verify with range
10. **A** - Smallest in right OR first ancestor from left
11. **A** - O(h) for call stack
12. **A** - O(n) choose middle
13. **A** - O(k + log n)
14. **A** - O(1) using threading
15. **A** - O(h + k) with inorder
16. **A** - O(h) using BST property
17. **A** - Min and max range
18. **A** - |height diff| ≤ 1
19. **A** - O(log n) operations
20. **A** - Only need min/max

**Score:**
- 18-20: Tree Master! 🌳
- 15-17: Excellent! ⭐
- 12-14: Good! 📚
- Below 12: Review theory 🔄

</details>
