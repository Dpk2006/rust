# Dynamic Programming Theory

## 📚 Overview
Dynamic Programming (DP) solves complex problems by breaking them into simpler subproblems, storing results to avoid recomputation.

**Key Principle:** Optimal substructure + Overlapping subproblems

## 🎯 When to Use DP

1. **Optimal substructure:** Optimal solution contains optimal sub-solutions
2. **Overlapping subproblems:** Same subproblems solved multiple times
3. **Choices:** You make decisions at each step

**Classic indicators:**
- "Maximum/minimum"
- "How many ways"
- "Is it possible"
- "Longest/shortest"

## 🔧 Two Approaches

### 1. Top-Down (Memoization)
Start with original problem, recursively solve, cache results.

```rust
use std::collections::HashMap;

fn fib_memo(n: usize, memo: &mut HashMap<usize, u64>) -> u64 {
    if n <= 1 {
        return n as u64;
    }
    
    if let Some(&result) = memo.get(&n) {
        return result;
    }
    
    let result = fib_memo(n - 1, memo) + fib_memo(n - 2, memo);
    memo.insert(n, result);
    result
}
```

**Pros:** Intuitive, only solves needed subproblems  
**Cons:** Recursion overhead, stack space

### 2. Bottom-Up (Tabulation)
Build solution iteratively from smallest subproblems.

```rust
fn fib_tab(n: usize) -> u64 {
    if n <= 1 {
        return n as u64;
    }
    
    let mut dp = vec![0; n + 1];
    dp[1] = 1;
    
    for i in 2..=n {
        dp[i] = dp[i - 1] + dp[i - 2];
    }
    
    dp[n]
}
```

**Pros:** No recursion, often faster  
**Cons:** Must solve all subproblems

## ⏱️ Complexity Patterns

| Pattern | Time | Space | Example |
|---------|------|-------|---------|
| 1D DP | O(n) | O(n) → O(1) | Fibonacci, House Robber |
| 2D DP | O(n²) | O(n²) → O(n) | LCS, Edit Distance |
| Knapsack | O(n*W) | O(n*W) → O(W) | 0/1 Knapsack |
| Interval DP | O(n³) | O(n²) | Matrix Chain |

## 🎯 Common Patterns

### 1. Linear DP (1D)
**Pattern:** `dp[i] = f(dp[i-1], dp[i-2], ...)`

**Fibonacci:**
```rust
dp[i] = dp[i-1] + dp[i-2]
```

**House Robber:**
```rust
dp[i] = max(dp[i-1], dp[i-2] + nums[i])
```

### 2. Grid DP (2D)
**Pattern:** `dp[i][j] = f(dp[i-1][j], dp[i][j-1], ...)`

**Unique Paths:**
```rust
dp[i][j] = dp[i-1][j] + dp[i][j-1]
```

**Minimum Path Sum:**
```rust
dp[i][j] = min(dp[i-1][j], dp[i][j-1]) + grid[i][j]
```

### 3. Knapsack
**0/1 Knapsack:**
```rust
dp[i][w] = max(
    dp[i-1][w],  // Don't take item i
    dp[i-1][w-weight[i]] + value[i]  // Take item i
)
```

**Unbounded Knapsack:**
```rust
dp[w] = max(dp[w], dp[w-weight[i]] + value[i])
```

### 4. String DP

**Longest Common Subsequence:**
```rust
if s1[i] == s2[j] {
    dp[i][j] = dp[i-1][j-1] + 1
} else {
    dp[i][j] = max(dp[i-1][j], dp[i][j-1])
}
```

**Edit Distance:**
```rust
if s1[i] == s2[j] {
    dp[i][j] = dp[i-1][j-1]
} else {
    dp[i][j] = 1 + min(
        dp[i-1][j],    // delete
        dp[i][j-1],    // insert
        dp[i-1][j-1]   // replace
    )
}
```

### 5. State Machine DP
**Stock Buy/Sell:**
```rust
// State: holding or not holding stock
hold[i] = max(hold[i-1], not_hold[i-1] - prices[i])
not_hold[i] = max(not_hold[i-1], hold[i-1] + prices[i])
```

## 🚀 Optimization Techniques

### 1. Space Optimization
Many 2D DP can reduce to 1D:
```rust
// Before: dp[i][j] = dp[i-1][j] + dp[i][j-1]
// After: dp[j] = dp[j] + dp[j-1]  (single row)
```

### 2. Rolling Array
Keep only last K rows/columns:
```rust
let mut dp = vec![vec![0; n]; 2];  // Only 2 rows instead of m rows
dp[i % 2][j] = ...  // Use modulo to alternate
```

### 3. State Compression
Use bitmasking for subsets.

## 🎓 Problem-Solving Steps

1. **Define state:** What does `dp[i]` or `dp[i][j]` represent?
2. **Find recurrence:** Relationship between current and previous states
3. **Base cases:** Initial values
4. **Order of computation:** Bottom-up direction
5. **Optimize space:** Can you reduce dimensions?

## 🌟 Classic Problems

**Beginner:**
1. Climbing Stairs
2. House Robber
3. Maximum Subarray

**Intermediate:**
4. Coin Change
5. Longest Increasing Subsequence
6. Unique Paths
7. House Robber II (circular)

**Advanced:**
8. Edit Distance
9. Longest Common Subsequence
10. 0/1 Knapsack
11. Word Break
12. Longest Palindromic Substring
13. Regular Expression Matching
14. Interleaving String
15. Wildcard Matching

## 💡 Key Insights
- Start with brute force recursion
- Identify overlapping subproblems
- Add memoization (top-down)
- Convert to tabulation (bottom-up)
- Optimize space if possible
- Draw the DP table to visualize!
