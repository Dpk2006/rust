# Stacks and Queues - Practice Problems

## 🎯 Easy Problems (1-5)

### Problem 1: Valid Parentheses
**Difficulty:** Easy  
**Time Complexity:** O(n)

**Problem:**
Given a string containing `(`, `)`, `{`, `}`, `[`, `]`, determine if the input string is valid. Open brackets must be closed by the same type in the correct order.

**Example:**
```
Input: s = "()[]{}"
Output: true
```

---

### Problem 2: Implement Queue using Stacks
**Difficulty:** Easy  
**Time Complexity:** Amortized O(1)

**Problem:**
Implement a FIFO queue using only two stacks.

---

### Problem 3: Implement Stack using Queues
**Difficulty:** Easy  
**Time Complexity:** O(n) push or pop

**Problem:**
Implement a LIFO stack using only two queues.

---

### Problem 4: Min Stack
**Difficulty:** Easy  
**Time Complexity:** O(1) all ops

**Problem:**
Design a stack that supports push, pop, top, and checking the minimum element in constant time.

---

### Problem 5: Moving Average from Data Stream
**Difficulty:** Easy  
**Time Complexity:** O(1)

**Problem:**
Calculate the moving average of the last size k elements.

**Hints:**
- Use a Queue.

---

## 🔥 Medium Problems (6-10)

### Problem 6: Daily Temperatures
**Difficulty:** Medium  
**Time Complexity:** O(n)

**Problem:**
Given array of temperatures, return how many days you act to wait until a warmer temperature.

**Example:**
```
Input: [73, 74, 75, 71, 69, 72, 76, 73]
Output: [1, 1, 4, 2, 1, 1, 0, 0]
```

**Hints:**
- Monotonic Decreasing Stack

---

### Problem 7: Evaluate Reverse Polish Notation (RPN)
**Difficulty:** Medium  
**Time Complexity:** O(n)

**Problem:**
Evaluate arithmetic expression in Reverse Polish Notation.

**Example:**
```
Input: ["2", "1", "+", "3", "*"]
Output: 9  // ((2 + 1) * 3)
```

---

### Problem 8: Simplify Path
**Difficulty:** Medium  
**Time Complexity:** O(n)

**Problem:**
Convert an absolute path (like `/home//foo/`) to the canonical path (no `..`, `.`, or `//`).

---

### Problem 9: Decode String
**Difficulty:** Medium  
**Time Complexity:** O(output size)

**Problem:**
Decode string like `3[a]2[bc]` -> `aaabcbc`.

**Hints:**
- Use two stacks: one for numbers, one for strings.

---

## 💪 Hard Problems (11-13)

### Problem 10: Largest Rectangle in Histogram
**Difficulty:** Hard  
**Time Complexity:** O(n)

**Problem:**
Find the largest rectangle in a histogram.

**Hints:**
- Monotonic Stack

---

### Problem 11: Sliding Window Maximum
**Difficulty:** Hard  
**Time Complexity:** O(n)

**Problem:**
Find maximum in each sliding window. (Often solved with Deque).

---

## 📝 Conceptual Questions

1. **Stack Overflow:** What causes it?
2. **Recursion vs Stack:** How are they related?
3. **Deque:** What is it and when do you use it?

---

**Solutions:** See [SOLUTIONS.md](./SOLUTIONS.md)
