# Dynamic Programming - Solutions

## Problem 1: Climbing Stairs

```rust
pub fn climb_stairs(n: usize) -> usize {
    if n <= 2 {
        return n;
    }
    
    let mut dp = vec![0; n + 1];
    dp[1] = 1;
    dp[2] = 2;
    
    for i in 3..=n {
        dp[i] = dp[i - 1] + dp[i - 2];
    }
    
    dp[n]
}

// Space optimized O(1)
pub fn climb_stairs_optimized(n: usize) -> usize {
    if n <= 2 {
        return n;
    }
    
    let (mut prev2, mut prev1) = (1, 2);
    
    for _ in 3..=n {
        let current = prev1 + prev2;
        prev2 = prev1;
        prev1 = current;
    }
    
    prev1
}
```

**Time:** O(n), **Space:** O(n) or O(1)

---

## Problem 2: House Robber

```rust
pub fn rob(nums: &[i32]) -> i32 {
    if nums.is_empty() {
        return 0;
    }
    if nums.len() == 1 {
        return nums[0];
    }
    
    let (mut prev2, mut prev1) = (0, 0);
    
    for &num in nums {
        let current = prev1.max(prev2 + num);
        prev2 = prev1;
        prev1 = current;
    }
    
    prev1
}
```

**Time:** O(n), **Space:** O(1)

---

## Problem 3: Unique Paths

```rust
pub fn unique_paths(m: usize, n: usize) -> usize {
    let mut dp = vec![vec![1; n]; m];
    
    for i in 1..m {
        for j in 1..n {
            dp[i][j] = dp[i - 1][j] + dp[i][j - 1];
        }
    }
    
    dp[m - 1][n - 1]
}

// Space optimized
pub fn unique_paths_optimized(m: usize, n: usize) -> usize {
    let mut dp = vec![1; n];
    
    for _ in 1..m {
        for j in 1..n {
            dp[j] += dp[j - 1];
        }
    }
    
    dp[n - 1]
}
```

**Time:** O(m * n), **Space:** O(n)

---

## Problem 5: Maximum Subarray (Kadane's)

```rust
pub fn max_subarray(nums: &[i32]) -> i32 {
    let mut max_so_far = nums[0];
    let mut max_ending_here = nums[0];
    
    for &num in nums.iter().skip(1) {
        max_ending_here = num.max(max_ending_here + num);
        max_so_far = max_so_far.max(max_ending_here);
    }
    
    max_so_far
}
```

**Time:** O(n), **Space:** O(1)

---

## Problem 6: Longest Palindromic Substring

```rust
pub fn longest_palindrome(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let n = chars.len();
    
    if n == 0 {
        return String::new();
    }
    
    let mut dp = vec![vec![false; n]; n];
    let (mut start, mut max_len) = (0, 1);
    
    // All single characters are palindromes
    for i in 0..n {
        dp[i][i] = true;
    }
    
    // Check for length 2
    for i in 0..n - 1 {
        if chars[i] == chars[i + 1] {
            dp[i][i + 1] = true;
            start = i;
            max_len = 2;
        }
    }
    
    // Check for lengths > 2
    for len in 3..=n {
        for i in 0..=n - len {
            let j = i + len - 1;
            
            if chars[i] == chars[j] && dp[i + 1][j - 1] {
                dp[i][j] = true;
                start = i;
                max_len = len;
            }
        }
    }
    
    s[start..start + max_len].to_string()
}
```

**Time:** O(n²), **Space:** O(n²)

---

## Problem 7: Edit Distance

```rust
pub fn min_distance(word1: &str, word2: &str) -> usize {
    let (m, n) = (word1.len(), word2.len());
    let chars1: Vec<char> = word1.chars().collect();
    let chars2: Vec<char> = word2.chars().collect();
    
    let mut dp = vec![vec![0; n + 1]; m + 1];
    
    // Base cases
    for i in 0..=m {
        dp[i][0] = i;
    }
    for j in 0..=n {
        dp[0][j] = j;
    }
    
    for i in 1..=m {
        for j in 1..=n {
            if chars1[i - 1] == chars2[j - 1] {
                dp[i][j] = dp[i - 1][j - 1];
            } else {
                dp[i][j] = 1 + dp[i - 1][j]      // Delete
                    .min(dp[i][j - 1])            // Insert
                    .min(dp[i - 1][j - 1]);       // Replace
            }
        }
    }
    
    dp[m][n]
}
```

**Time:** O(m * n), **Space:** O(m * n)

---

## Problem 11: Longest Increasing Subsequence

```rust
pub fn length_of_lis(nums: &[i32]) -> usize {
    if nums.is_empty() {
        return 0;
    }
    
    let n = nums.len();
    let mut dp = vec![1; n];
    let mut max_len = 1;
    
    for i in 1..n {
        for j in 0..i {
            if nums[i] > nums[j] {
                dp[i] = dp[i].max(dp[j] + 1);
            }
        }
        max_len = max_len.max(dp[i]);
    }
    
    max_len
}

// O(n log n) solution using binary search
pub fn length_of_lis_optimized(nums: &[i32]) -> usize {
    let mut tails = Vec::new();
    
    for &num in nums {
        match tails.binary_search(&num) {
            Ok(_) => {},  // Duplicate, skip
            Err(pos) => {
                if pos == tails.len() {
                    tails.push(num);
                } else {
                    tails[pos] = num;
                }
            }
        }
    }
    
    tails.len()
}
```

**Time:** O(n²) or O(n log n), **Space:** O(n)

---

## 🧪 Testing

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_climb_stairs() {
        assert_eq!(climb_stairs(2), 2);
        assert_eq!(climb_stairs(3), 3);
    }
    
    #[test]
    fn test_house_robber() {
        assert_eq!(rob(&[2, 7, 9, 3, 1]), 12);
        assert_eq!(rob(&[1, 2, 3, 1]), 4);
    }
    
    #[test]
    fn test_max_subarray() {
        assert_eq!(max_subarray(&[-2, 1, -3, 4, -1, 2, 1, -5, 4]), 6);
    }
}
```
