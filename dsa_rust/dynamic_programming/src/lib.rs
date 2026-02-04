//! Dynamic Programming Examples

/// Fibonacci with memoization
pub fn fibonacci(n: usize) -> u64 {
    let mut memo = vec![0; n + 1];
    fib_helper(n, &mut memo)
}

fn fib_helper(n: usize, memo: &mut Vec<u64>) -> u64 {
    if n <= 1 {
        return n as u64;
    }
    
    if memo[n] != 0 {
        return memo[n];
    }
    
    memo[n] = fib_helper(n - 1, memo) + fib_helper(n - 2, memo);
    memo[n]
}

/// 0/1 Knapsack Problem
pub fn knapsack(weights: &[usize], values: &[usize], capacity: usize) -> usize {
    let n = weights.len();
    let mut dp = vec![vec![0; capacity + 1]; n + 1];
    
    for i in 1..=n {
        for w in 1..=capacity {
            if weights[i - 1] <= w {
                dp[i][w] = dp[i - 1][w].max(
                    values[i - 1] + dp[i - 1][w - weights[i - 1]]
                );
            } else {
                dp[i][w] = dp[i - 1][w];
            }
        }
    }
    
    dp[n][capacity]
}

/// Longest Common Subsequence
pub fn lcs(text1: &str, text2: &str) -> usize {
    let m = text1.len();
    let n = text2.len();
    let mut dp = vec![vec![0; n + 1]; m + 1];
    
    let chars1: Vec<char> = text1.chars().collect();
    let chars2: Vec<char> = text2.chars().collect();
    
    for i in 1..=m {
        for j in 1..=n {
            if chars1[i - 1] == chars2[j - 1] {
                dp[i][j] = dp[i - 1][j - 1] + 1;
            } else {
                dp[i][j] = dp[i - 1][j].max(dp[i][j - 1]);
            }
        }
    }
    
    dp[m][n]
}

/// Coin Change - minimum coins needed
pub fn coin_change(coins: &[usize], amount: usize) -> Option<usize> {
    let mut dp = vec![usize::MAX; amount + 1];
    dp[0] = 0;
    
    for i in 1..=amount {
        for &coin in coins {
            if coin <= i && dp[i - coin] != usize::MAX {
                dp[i] = dp[i].min(dp[i - coin] + 1);
            }
        }
    }
    
    if dp[amount] == usize::MAX {
        None
    } else {
        Some(dp[amount])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_fibonacci() {
        assert_eq!(fibonacci(0), 0);
        assert_eq!(fibonacci(1), 1);
        assert_eq!(fibonacci(10), 55);
        assert_eq!(fibonacci(20), 6765);
    }
    
    #[test]
    fn test_knapsack() {
        let weights = vec![1, 3, 4, 5];
        let values = vec![1, 4, 5, 7];
        let capacity = 7;
        assert_eq!(knapsack(&weights, &values, capacity), 9);
    }
    
    #[test]
    fn test_lcs() {
        assert_eq!(lcs("abcde", "ace"), 3);
        assert_eq!(lcs("abc", "abc"), 3);
        assert_eq!(lcs("abc", "def"), 0);
    }
    
    #[test]
    fn test_coin_change() {
        assert_eq!(coin_change(&[1, 2, 5], 11), Some(3));
        assert_eq!(coin_change(&[2], 3), None);
        assert_eq!(coin_change(&[1], 0), Some(0));
    }
}
