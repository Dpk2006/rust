# Arrays & Vectors - Solutions

## Problem 1: Find Maximum Element

```rust
pub fn find_max(arr: &[i32]) -> Option<i32> {
    if arr.is_empty() {
        return None;
    }
    
    let mut max = arr[0];
    for &num in arr.iter().skip(1) {
        if num > max {
            max = num;
        }
    }
    Some(max)
}

// Alternative: Using iterator
pub fn find_max_iter(arr: &[i32]) -> Option<i32> {
    arr.iter().max().copied()
}
```

**Time:** O(n), **Space:** O(1)

---

## Problem 2: Reverse Array In-Place

```rust
pub fn reverse(arr: &mut [i32]) {
    let mut left = 0;
    let mut right = arr.len().saturating_sub(1);
    
    while left < right {
        arr.swap(left, right);
        left += 1;
        right = right.saturating_sub(1);
    }
}
```

**Time:** O(n), **Space:** O(1)

---

## Problem 3: Sum of Array

```rust
pub fn sum(arr: &[i32]) -> i32 {
    arr.iter().sum()
}

// Manual implementation
pub fn sum_manual(arr: &[i32]) -> i32 {
    let mut total = 0;
    for &num in arr {
        total += num;
    }
    total
}
```

**Time:** O(n), **Space:** O(1)

---

## Problem 4: Find Second Largest

```rust
pub fn second_largest(arr: &[i32]) -> Option<i32> {
    if arr.len() < 2 {
        return None;
    }
    
    let mut largest = i32::MIN;
    let mut second = i32::MIN;
    
    for &num in arr {
        if num > largest {
            second = largest;
            largest = num;
        } else if num > second && num != largest {
            second = num;
        }
    }
    
    if second == i32::MIN {
        None
    } else {
        Some(second)
    }
}
```

**Time:** O(n), **Space:** O(1)

---

## Problem 5: Remove Duplicates (Sorted Array)

```rust
pub fn remove_duplicates(arr: &mut Vec<i32>) -> usize {
    if arr.is_empty() {
        return 0;
    }
    
    let mut write = 1;
    for read in 1..arr.len() {
        if arr[read] != arr[read - 1] {
            arr[write] = arr[read];
            write += 1;
        }
    }
    
    arr.truncate(write);
    write
}
```

**Time:** O(n), **Space:** O(1)

---

## Problem 6: Rotate Array

```rust
pub fn rotate(arr: &mut [i32], k: usize) {
    let n = arr.len();
    if n == 0 {
        return;
    }
    
    let k = k % n;
    
    // Reverse entire array
    arr.reverse();
    // Reverse first k elements
    arr[..k].reverse();
    // Reverse remaining elements
    arr[k..].reverse();
}
```

**Time:** O(n), **Space:** O(1)

---

## Problem 7: Two Sum

```rust
use std::collections::HashMap;

pub fn two_sum(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    let mut map = HashMap::new();
    
    for (i, &num) in nums.iter().enumerate() {
        let complement = target - num;
        if let Some(&j) = map.get(&complement) {
            return Some((j, i));
        }
        map.insert(num, i);
    }
    
    None
}
```

**Time:** O(n), **Space:** O(n)

---

## Problem 8: Move Zeros

```rust
pub fn move_zeros(arr: &mut [i32]) {
    let mut write = 0;
    
    // Move non-zeros to front
    for read in 0..arr.len() {
        if arr[read] != 0 {
            arr[write] = arr[read];
            write += 1;
        }
    }
    
    // Fill rest with zeros
    while write < arr.len() {
        arr[write] = 0;
        write += 1;
    }
}
```

**Time:** O(n), **Space:** O(1)

---

## Problem 9: Contains Duplicate

```rust
use std::collections::HashSet;

pub fn contains_duplicate(arr: &[i32]) -> bool {
    let mut seen = HashSet::new();
    
    for &num in arr {
        if !seen.insert(num) {
            return true;
        }
    }
    
    false
}

// Alternative: Sort first
pub fn contains_duplicate_sort(arr: &mut [i32]) -> bool {
    if arr.len() < 2 {
        return false;
    }
    
    arr.sort_unstable();
    for i in 1..arr.len() {
        if arr[i] == arr[i - 1] {
            return true;
        }
    }
    false
}
```

**Time:** O(n), **Space:** O(n) [HashSet], O(1) [sort version needs O(n log n) time]

---

## Problem 10: Merge Sorted Arrays

```rust
pub fn merge_sorted(arr1: &[i32], arr2: &[i32]) -> Vec<i32> {
    let mut result = Vec::with_capacity(arr1.len() + arr2.len());
    let (mut i, mut j) = (0, 0);
    
    while i < arr1.len() && j < arr2.len() {
        if arr1[i] <= arr2[j] {
            result.push(arr1[i]);
            i += 1;
        } else {
            result.push(arr2[j]);
            j += 1;
        }
    }
    
    result.extend_from_slice(&arr1[i..]);
    result.extend_from_slice(&arr2[j..]);
    
    result
}
```

**Time:** O(n + m), **Space:** O(n + m)

---

## Problem 11: Maximum Subarray Sum (Kadane's Algorithm)

```rust
pub fn max_subarray(arr: &[i32]) -> i32 {
    if arr.is_empty() {
        return 0;
    }
    
    let mut max_so_far = arr[0];
    let mut max_ending_here = arr[0];
    
    for &num in arr.iter().skip(1) {
        max_ending_here = num.max(max_ending_here + num);
        max_so_far = max_so_far.max(max_ending_here);
    }
    
    max_so_far
}
```

**Time:** O(n), **Space:** O(1)

---

## Problem 12: Product Except Self

```rust
pub fn product_except_self(nums: &[i32]) -> Vec<i32> {
    let n = nums.len();
    let mut result = vec![1; n];
    
    // Left products
    let mut left = 1;
    for i in 0..n {
        result[i] = left;
        left *= nums[i];
    }
    
    // Right products
    let mut right = 1;
    for i in (0..n).rev() {
        result[i] *= right;
        right *= nums[i];
    }
    
    result
}
```

**Time:** O(n), **Space:** O(1) excluding output

---

## Problem 13: Find Missing Number

```rust
pub fn find_missing(nums: &[i32]) -> i32 {
    let n = nums.len() as i32;
    let expected_sum = n * (n + 1) / 2;
    let actual_sum: i32 = nums.iter().sum();
    expected_sum - actual_sum
}

// Alternative: XOR
pub fn find_missing_xor(nums: &[i32]) -> i32 {
    let n = nums.len() as i32;
    let mut xor = n;
    
    for (i, &num) in nums.iter().enumerate() {
        xor ^= i as i32 ^ num;
    }
    
    xor
}
```

**Time:** O(n), **Space:** O(1)

---

## Problem 14: Sliding Window Maximum

```rust
use std::collections::VecDeque;

pub fn max_sliding_window(nums: &[i32], k: usize) -> Vec<i32> {
    let mut result = Vec::new();
    let mut deque: VecDeque<usize> = VecDeque::new();
    
    for i in 0..nums.len() {
        // Remove elements outside window
        while !deque.is_empty() && deque[0] <= i.saturating_sub(k) {
            deque.pop_front();
        }
        
        // Remove smaller elements (won't be max)
        while !deque.is_empty() && nums[*deque.back().unwrap()] < nums[i] {
            deque.pop_back();
        }
        
        deque.push_back(i);
        
        if i >= k - 1 {
            result.push(nums[deque[0]]);
        }
    }
    
    result
}
```

**Time:** O(n), **Space:** O(k)

---

## Problem 15: Trapping Rain Water

```rust
pub fn trap(height: &[i32]) -> i32 {
    if height.len() < 3 {
        return 0;
    }
    
    let mut left = 0;
    let mut right = height.len() - 1;
    let mut left_max = 0;
    let mut right_max = 0;
    let mut water = 0;
    
    while left < right {
        if height[left] < height[right] {
            if height[left] >= left_max {
                left_max = height[left];
            } else {
                water += left_max - height[left];
            }
            left += 1;
        } else {
            if height[right] >= right_max {
                right_max = height[right];
            } else {
                water += right_max - height[right];
            }
            right -= 1;
        }
    }
    
    water
}
```

**Time:** O(n), **Space:** O(1)

---

## 🧪 Testing Your Solutions

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_find_max() {
        assert_eq!(find_max(&[1, 5, 3, 9, 2]), Some(9));
        assert_eq!(find_max(&[]), None);
    }
    
    #[test]
    fn test_reverse() {
        let mut arr = [1, 2, 3, 4, 5];
        reverse(&mut arr);
        assert_eq!(arr, [5, 4, 3, 2, 1]);
    }
    
    // Add more tests...
}
```

---

**Practice tip:** Try solving each problem yourself before looking at solutions!
