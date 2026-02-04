# Dynamic Programming - Practice Problems

## 🎯 Classic DP Problems (1-5)

### Problem 1: Climbing Stairs
**Difficulty:** Easy  
**Time Complexity:** O(n)

**Problem:**
Ways to climb n stairs (1 or 2 steps at a time).

**Example:**
```
Input: n = 3
Output: 3 (1+1+1, 1+2, 2+1)
```

---

### Problem 2: House Robber
**Difficulty:** Medium  
**Time Complexity:** O(n)

**Problem:**
Maximum money from houses without robbing adjacent ones.

**Example:**
```
Input: [2, 7, 9, 3, 1]
Output: 12 (2 + 9 + 1)
```

---

### Problem 3: Unique Paths
**Difficulty:** Medium  
**Time Complexity:** O(m * n)

**Problem:**
Unique paths from top-left to bottom-right in grid.

**Example:**
```
Input: m = 3, n = 2
Output: 3
```

---

### Problem 4: Min Cost Climbing Stairs
**Difficulty:** Easy-Medium  
**Time Complexity:** O(n)

**Problem:**
Minimum cost to reach top (can start at index 0 or 1).

**Example:**
```
Input: cost = [10, 15, 20]
Output: 15 (start at index 1)
```

---

### Problem 5: Maximum Subarray (Kadane's)
**Difficulty:** Medium  
**Time Complexity:** O(n)

**Problem:**
Find contiguous subarray with largest sum.

**Example:**
```
Input: [-2, 1, -3, 4, -1, 2, 1, -5, 4]
Output: 6 ([4, -1, 2, 1])
```

---

## 🔥 String DP (6-10)

### Problem 6: Longest Palindromic Substring
**Difficulty:** Medium  
**Time Complexity:** O(n²)

**Problem:**
Find longest palindromic substring.

**Example:**
```
Input: "babad"
Output: "bab" or "aba"
```

---

### Problem 7: Edit Distance
**Difficulty:** Hard  
**Time Complexity:** O(m * n)

**Problem:**
Minimum operations to convert word1 to word2.

**Example:**
```
Input: word1 = "horse", word2 = "ros"
Output: 3 (horse -> rorse -> rose -> ros)
```

---

### Problem 8: Longest Common Substring
**Difficulty:** Medium  
**Time Complexity:** O(m * n)

**Problem:**
Length of longest common substring (must be contiguous).

**Example:**
```
Input: "ABCDGH", "ACDGHR"
Output: 4 ("CDGH")
```

---

### Problem 9: Palindrome Partitioning II
**Difficulty:** Hard  
**Time Complexity:** O(n²)

**Problem:**
Minimum cuts to partition string into palindromes.

**Example:**
```
Input: "aab"
Output: 1 ("aa" | "b")
```

---

### Problem 10: Regular Expression Matching
**Difficulty:** Hard  
**Time Complexity:** O(m * n)

**Problem:**
Implement regex matching with '.' and '*'.

---

## 💪 Subsequence DP (11-15)

### Problem 11: Longest Increasing Subsequence
**Difficulty:** Medium  
**Time Complexity:** O(n²) or O(n log n)

**Problem:**
Length of longest strictly increasing subsequence.

**Example:**
```
Input: [10, 9, 2, 5, 3, 7, 101, 18]
Output: 4 ([2, 3, 7, 101])
```

---

### Problem 12: Maximum Length of Pair Chain
**Difficulty:** Medium  
**Time Complexity:** O(n²) or O(n log n)

**Problem:**
Longest chain of pairs where pair[i][1] < pair[j][0].

---

### Problem 13: Russian Doll Envelopes
**Difficulty:** Hard  
**Time Complexity:** O(n log n)

**Problem:**
Maximum nested envelopes (width and height both increase).

---

### Problem 14: Delete and Earn
**Difficulty:** Medium  
**Time Complexity:** O(n + max(nums))

**Problem:**
Maximum points from deleting numbers (deleting n removes all n and n±1).

---

### Problem 15: Best Time to Buy/Sell Stock IV
**Difficulty:** Hard  
**Time Complexity:** O(n * k)

**Problem:**
Maximum profit with at most k transactions.

---

## 📝 Tips for Solving DP

1. **Identify if DP:** Optimal substructure + overlapping subproblems?
2. **Define state:** What information changes between subproblems?
3. **Write recurrence:** How does dp[i] relate to previous states?
4. **Base cases:** What are the smallest subproblems?
5. **Compute order:** Bottom-up or top-down?
6. **Optimize space:** Can you use O(1) instead of O(n)?

---

**Solutions:** See [SOLUTIONS.md](./SOLUTIONS.md)
