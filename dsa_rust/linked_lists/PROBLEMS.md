# Linked Lists - Practice Problems

## 🎯 Easy Problems (1-5)

### Problem 1: Reverse Linked List
**Difficulty:** Easy  
**Time Complexity:** O(n)

**Problem:**
Reverse a singly linked list iteratively and recursively.

**Example:**
```
Input: 1->2->3->4->5->NULL
Output: 5->4->3->2->1->NULL
```

---

### Problem 2: Detect Cycle
**Difficulty:** Easy  
**Time Complexity:** O(n)

**Problem:**
Determine if the linked list has a cycle in it.

**Hints:**
- Floyd's Cycle-Finding Algorithm (Tortoise and Hare)

---

### Problem 3: Merge Two Sorted Lists
**Difficulty:** Easy  
**Time Complexity:** O(n + m)

**Problem:**
Merge two sorted linked lists and return it as a sorted list.

---

### Problem 4: Remove Duplicates
**Difficulty:** Easy  
**Time Complexity:** O(n)

**Problem:**
Given a sorted linked list, delete all duplicates such that each element appears only once.

---

### Problem 5: Middle of the Linked List
**Difficulty:** Easy  
**Time Complexity:** O(n)

**Problem:**
Return the middle node of the linked list.

**Hints:**
- Fast and slow pointers
- Fast moves 2 steps, slow moves 1 step

---

## 🔥 Medium Problems (6-10)

### Problem 6: Remove Nth Node From End
**Difficulty:** Medium  
**Time Complexity:** O(n)

**Problem:**
Remove the n-th node from the end of the list and return its head.

**Hints:**
- Two pointers separated by distance n

---

### Problem 7: Add Two Numbers
**Difficulty:** Medium  
**Time Complexity:** O(max(n, m))

**Problem:**
Two lists represent reversed integers. Add them and return as a linked list.

**Example:**
```
Input: (2 -> 4 -> 3) + (5 -> 6 -> 4)
Output: 7 -> 0 -> 8  // 342 + 465 = 807
```

---

### Problem 8: Palindrome Linked List
**Difficulty:** Easy-Medium  
**Time Complexity:** O(n), Space: O(1)

**Problem:**
Check if linked list is a palindrome.

**Hints:**
- Find middle
- Reverse second half
- Compare halves

---

### Problem 9: Intersection of Two Linked Lists
**Difficulty:** Easy  
**Time Complexity:** O(n + m)

**Problem:**
Find the node at which the intersection of two singly linked lists begins.

---

### Problem 10: Copy List with Random Pointer
**Difficulty:** Medium  
**Time Complexity:** O(n)

**Problem:**
Deep copy a linked list where each node has a random pointer.

---

## 💪 Hard Problems (11-13)

### Problem 11: Merge k Sorted Lists
**Difficulty:** Hard  
**Time Complexity:** O(N log k)

**Problem:**
Merge k sorted linked lists into one sorted linked list.

**Hints:**
- Min Heap (Priority Queue)

---

### Problem 12: Reverse Nodes in k-Group
**Difficulty:** Hard  
**Time Complexity:** O(n)

**Problem:**
Reverse nodes of a linked list k at a time.

---

## 📝 Conceptual Questions

1. **Arrays vs Linked Lists:** When would you check one over the other?
2. **Memory:** Why might a linked list use more memory than an array?
3. **Rust specifics:** Why are linked lists difficult to implement in Rust? (Hint: Ownership/Borrowing rules)

---

**Solutions:** See [SOLUTIONS.md](./SOLUTIONS.md)
