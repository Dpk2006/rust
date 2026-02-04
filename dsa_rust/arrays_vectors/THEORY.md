# Array & Vector Theory

## 📚 Overview
Arrays and vectors are fundamental sequential data structures in Rust.

## 🔍 Key Differences

| Feature | Array `[T; N]` | Vector `Vec<T>` |
|---------|---------------|-----------------|
| Size | Fixed at compile time | Dynamic, grows as needed |
| Allocation | Stack (usually) | Heap |
| Performance | Fastest (no indirection) | Minimal overhead |
| Use Case | Known size, performance critical | Unknown size, flexibility |

## ⏱️ Time Complexity

| Operation | Array | Vector |
|-----------|-------|--------|
| Access by index | O(1) | O(1) |
| Insert at end | N/A | O(1) amortized* |
| Insert at position | N/A | O(n) |
| Remove from end | N/A | O(1) |
| Remove from position | N/A | O(n) |
| Search (unsorted) | O(n) | O(n) |
| Search (sorted) | O(log n) | O(log n) |

*Amortized: occasionally O(n) when resizing, but O(1) on average

## 💾 Space Complexity
- Array: O(n) - exactly n elements
- Vector: O(n) - n elements + extra capacity for growth

## 🎯 Common Patterns

### 1. Two Pointers
```rust
fn two_sum_sorted(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    let (mut left, mut right) = (0, nums.len() - 1);
    
    while left < right {
        let sum = nums[left] + nums[right];
        match sum.cmp(&target) {
            std::cmp::Ordering::Equal => return Some((left, right)),
            std::cmp::Ordering::Less => left += 1,
            std::cmp::Ordering::Greater => right -= 1,
        }
    }
    None
}
```

**When to use:** Sorted arrays, finding pairs, palindrome checking

### 2. Sliding Window
```rust
fn max_sum_subarray(nums: &[i32], k: usize) -> i32 {
    let mut window_sum: i32 = nums[..k].iter().sum();
    let mut max_sum = window_sum;
    
    for i in k..nums.len() {
        window_sum = window_sum - nums[i - k] + nums[i];
        max_sum = max_sum.max(window_sum);
    }
    max_sum
}
```

**When to use:** Subarray/substring problems, fixed/variable windows

### 3. Prefix Sum
```rust
fn build_prefix_sum(nums: &[i32]) -> Vec<i32> {
    let mut prefix = vec![0; nums.len() + 1];
    for i in 0..nums.len() {
        prefix[i + 1] = prefix[i] + nums[i];
    }
    prefix
}

fn range_sum(prefix: &[i32], left: usize, right: usize) -> i32 {
    prefix[right + 1] - prefix[left]
}
```

**When to use:** Range queries, subarray sums

### 4. Kadane's Algorithm (Max Subarray)
```rust
fn max_subarray_sum(nums: &[i32]) -> i32 {
    let mut max_ending_here = 0;
    let mut max_so_far = i32::MIN;
    
    for &num in nums {
        max_ending_here = (max_ending_here + num).max(num);
        max_so_far = max_so_far.max(max_ending_here);
    }
    max_so_far
}
```

**When to use:** Maximum subarray problems

## 🚀 Optimization Tips

1. **Preallocate**: `Vec::with_capacity(n)` avoids reallocations
2. **Avoid frequent insertions/deletions**: Use different data structure
3. **Batch operations**: Collect changes, apply once
4. **Consider slices**: `&[T]` for borrowing without ownership

## 🎓 When to Use Each

**Use Arrays when:**
- Size known at compile time
- Performance critical (no heap allocation)
- Small, fixed collections

**Use Vectors when:**
- Dynamic size
- Unknown size at compile time
- Need to grow/shrink

## 🌟 Real-World Applications
- **Image processing:** 2D arrays for pixels
- **Game boards:** Chess, Sudoku grids
- **Buffers:** Network packets, file I/O
- **Time series:** Stock prices, sensor data
- **Caches:** LRU cache with vector backing

## Common Interview Problems
1. Two Sum
2. Maximum Subarray (Kadane's)
3. Rotate Array
4. Merge Sorted Arrays
5. Container With Most Water
6. Trapping Rain Water
7. Product of Array Except Self
8. Find Missing Number
