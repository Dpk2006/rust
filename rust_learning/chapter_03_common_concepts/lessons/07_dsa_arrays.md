# DSA Module: Arrays and Vectors

## 🎯 Objective
Learn fundamental array algorithms in Rust!

---

## 📚 Basic Operations

### Linear Search
```rust
fn linear_search(arr: &[i32], target: i32) -> Option<usize> {
    for (index, &item) in arr.iter().enumerate() {
        if item == target {
            return Some(index);
        }
    }
    None
}
```

### Binary Search (sorted array)
```rust
fn binary_search(arr: &[i32], target: i32) -> Option<usize> {
    let mut left = 0;
    let mut right = arr.len();
    
    while left < right {
        let mid = left + (right - left) / 2;
        if arr[mid] == target {
            return Some(mid);
        } else if arr[mid] < target {
            left = mid + 1;
        } else {
            right = mid;
        }
    }
    None
}
```

---

## 🔄 Two Pointer Technique

### Reverse Array
```rust
fn reverse(arr: &mut [i32]) {
    let mut left = 0;
    let mut right = arr.len() - 1;
    
    while left < right {
        arr.swap(left, right);
        left += 1;
        right -= 1;
    }
}
```

---

## 📊 Common Problems

### Find Maximum
```rust
fn find_max(arr: &[i32]) -> Option<i32> {
    arr.iter().max().copied()
}
```

### Sum of Array
```rust
fn sum(arr: &[i32]) -> i32 {
    arr.iter().sum()
}
```

### Remove Duplicates
```rust
fn remove_duplicates(arr: &[i32]) -> Vec<i32> {
    let mut result = Vec::new();
    for &item in arr {
        if !result.contains(&item) {
            result.push(item);
        }
    }
    result
}
```

---

## ✅ Practice Problems

1. Find second largest element
2. Rotate array by k positions
3. Find pair with given sum
4. Merge two sorted arrays
5. Move zeros to end

---

**Complete exercises in:** `tests/exercises.rs`
