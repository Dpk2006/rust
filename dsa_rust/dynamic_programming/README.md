# Dynamic Programming - DSA Module

## 📚 What is Dynamic Programming?

**DP** optimizes recursive solutions by storing results.

**Key Characteristics:**
1. **Optimal substructure** - Optimal solution contains optimal sub-solutions
2. **Overlapping subproblems** - Same subproblems solved multiple times

**Approaches:**
- **Top-Down (Memoization)** - Recursive + cache
- **Bottom-Up (Tabulation)** - Iterative + table

---

## 🎯 Implemented Problems

### 1. Fibonacci Sequence

**Problem:** Compute nth Fibonacci number

**Naive:** O(2^n)  
**DP:** O(n) time, O(n) space

```rust
let fib_10 = fibonacci(10);  // 55
```

---

### 2. 0/1 Knapsack

**Problem:** Maximize value with weight constraint

**Time:** O(n * capacity)  
**Space:** O(n * capacity)

```rust
let weights = vec![1, 3, 4, 5];
let values = vec![1, 4, 5, 7];
let max_value = knapsack(&weights, &values, 7);  // 9
```

---

### 3. Longest Common Subsequence (LCS)

**Problem:** Find longest subsequence in both strings

**Time:** O(m * n)  
**Space:** O(m * n)

```rust
let length = lcs("abcde", "ace");  // 3 (ace)
```

---

### 4. Coin Change

**Problem:** Minimum coins to make amount

**Time:** O(amount * coins)  
**Space:** O(amount)

```rust
let min_coins = coin_change(&[1, 2, 5], 11);  // Some(3)
```

---

## 🧪 Run Tests
```bash
cargo test
```

---

## 💡 More DP Problems to Practice

1. **Edit Distance** - Min operations to convert strings
2. **Subset Sum** - Does subset sum to target?
3. **Longest Increasing Subsequence**
4. **Matrix Chain Multiplication**
5. **Rod Cutting**
6. **House Robber**
7. **Climbing Stairs**
8. **Unique Paths** in grid

---

## 🎓 DP Problem-Solving Pattern

1. **Identify if DP** - Overlapping subproblems?
2. **Define state** - What changes between subproblems?
3. **Write recurrence** - dp[i] = f(dp[i-1], ...)
4. **Base cases** - Smallest subproblem
5. **Compute order** - Build up from base
6. **Extract answer** - Usually dp[n]

---

**Mastering DP is crucial for coding interviews!**
