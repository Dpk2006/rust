# Dynamic Programming - Practice Problems (Unsolved)

## Easy (1-5)

### 1. Climbing Stairs
How many ways to climb n stairs (1 or 2 steps at a time)?
```rust
fn climb_stairs(n: i32) -> i32 {
    // dp[i] = dp[i-1] + dp[i-2]
}
```

### 2. House Robber
Rob houses, can't rob adjacent. Find maximum.
```rust
fn rob(nums: Vec<i32>) -> i32 {
    // dp[i] = max(dp[i-1], dp[i-2] + nums[i])
}
```

### 3. Min Cost Climbing Stairs
Pay cost to step, find minimum cost to reach top.

### 4. Fibonacci Number
Classic DP problem.

### 5. Divisor Game
Alice and Bob game with optimal play.

## Medium (6-15)

### 6. Coin Change
Minimum coins to make amount.
```rust
fn coin_change(coins: Vec<i32>, amount: i32) -> i32 {
    // dp[amount] = min(dp[amount - coin] + 1)
}
```

### 7. Longest Increasing Subsequence
Find LIS length. O(n²) DP or O(n log n) with binary search.

### 8. Longest Common Subsequence
LCS of two strings.
```rust
fn longest_common_subsequence(text1: String, text2: String) -> i32 {
    // 2D DP
}
```

### 9. Unique Paths
Grid paths from top-left to bottom-right.

### 10. Unique Paths II
With obstacles.

### 11. Minimum Path Sum
Find path with minimum sum in grid.

### 12. House Robber II
Houses arranged in circle.

### 13. Word Break
Can string be segmented into words from dictionary?

### 14. Coin Change 2
Count number of ways to make amount.

### 15. Partition Equal Subset Sum
Can partition into two equal-sum subsets?

## Hard (16-20)

### 16. Edit Distance
Minimum operations to convert one string to another.
```rust
fn min_distance(word1: String, word2: String) -> i32 {
    // Classic DP: insert, delete, replace
}
```

### 17. Regular Expression Matching
Implement regex with '.' and '*'.

### 18. Wildcard Matching
Implement wildcard with '?' and '*'.

### 19. Longest Valid Parentheses
Find length of longest valid parentheses substring.

### 20. Distinct Subsequences
Count distinct subsequences of s that equal t.

---
**Hints in `THEORY.md`, Solutions in `SOLUTIONS.md`**
