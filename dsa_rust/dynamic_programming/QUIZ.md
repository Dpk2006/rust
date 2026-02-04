# Dynamic Programming Quiz

## Questions 1-20

### Basics (1-5)

**Q1:** DP requires?
- A) Optimal substructure + overlapping subproblems
- B) Only optimal substructure
- C) Only overlapping subproblems
- D) Neither

**Q2:** Top-down DP uses?
- A) Memoization (caching)
- B) Tabulation
- C) Greedy
- D) Divide and conquer

**Q3:** Bottom-up DP uses?
- A) Tabulation (iterative)
- B) Recursion only
- C) Memoization
- D) Backtracking

**Q4:** Fibonacci DP time?
- A) O(n)
- B) O(2^n)
- C) O(n²)
- D) O(log n)

**Q5:** Overlapping subproblems means?
- A) Same subproblems computed multiple times
- B) Problems don't overlap
- C) Single computation each
- D) No recursion

### Patterns (6-10)

**Q6:** House Robber recurrence?
- A) dp[i] = max(dp[i-1], dp[i-2] + nums[i])
- B) dp[i] = dp[i-1] + dp[i-2]
- C) dp[i] = max(dp[i-1], nums[i])
- D) dp[i] = dp[i-1] * nums[i]

**Q7:** 0/1 Knapsack space?
- A) O(n*W) → can optimize to O(W)
- B) Always O(n²)
- C) O(1)
- D) O(2^n)

**Q8:** LCS (Longest Common Subsequence) time?
- A) O(m*n)
- B) O(m+n)
- C) O(max(m,n))
- D) O(m*n²)

**Q9:** Coin Change problem type?
- A) Unbounded knapsack
- B) 0/1 knapsack
- C) Greedy
- D) Two pointers

**Q10:** Grid DP (unique paths) pattern?
- A) dp[i][j] = dp[i-1][j] + dp[i][j-1]
- B) dp[i][j] = dp[i-1][j-1]
- C) dp[i][j] = max(dp[i-1][j], dp[i][j-1])
- D) dp[i][j] = dp[i][j]

### Complexity (11-15)

**Q11:** Edit Distance time?
- A) O(m*n)
- B) O(m+n)
- C) O(max(m,n))
- D) O(m²*n²)

**Q12:** Space optimizing 2D DP to 1D?
- A) Keep only current/previous row
- B) Impossible
- C) Always requires 2D
- D) Use recursion

**Q13:** Matrix Chain Multiplication time?
- A) O(n³)
- B) O(n²)
- C) O(n)
- D) O(2^n)

**Q14:** Longest Increasing Subsequence optimal?
- A) O(n log n) with binary search
- B) O(n²) always
- C) O(n)
- D) O(2^n)

**Q15:** State machine DP (stocks)?
- A) Track different states (hold/not hold)
- B) Single state only
- C) Greedy sufficient
- D) No DP needed

### Advanced (16-20)

**Q16:** When NOT to use DP?
- A) Greedy gives optimal solution
- B) Optimal substructure exists
- C) Overlapping subproblems exist
- D) Always use DP

**Q17:** Palindrome partitioning DP?
- A) dp[i][j] = is substring palindrome
- B) Single dimension
- C) No DP needed
- D) Greedy solution

**Q18:** Subset sum time?
- A) O(n*sum)
- B) O(n)
- C) O(n²)
- D) O(2^n) always

**Q19:** DP vs Greedy?
- A) DP explores all, Greedy makes local choices
- B) Same thing
- C) Greedy always better
- D) DP always faster

**Q20:** Identifying DP problem?
- A) "Count ways", "min/max", optimal substructure
- B) Only sorting problems
- C) No patterns exist
- D) Always obvious

---

<details>
<summary><b>Answers</b></summary>

All: **A**

**Score:**
- 18-20: DP Master! 💎
- 15-17: Excellent! ⭐
- 12-14: Good! 📚
- Below 12: Review theory 🔄

</details>
