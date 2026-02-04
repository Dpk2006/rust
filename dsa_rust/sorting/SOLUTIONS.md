# Sorting Algorithms - Solutions

## Problem 1: Quick Sort

```rust
pub fn quick_sort<T: Ord>(arr: &mut [T]) {
    if arr.len() <= 1 {
        return;
    }
    
    let len = arr.len();
    let pivot_index = partition(arr);
    
    quick_sort(&mut arr[0..pivot_index]);
    quick_sort(&mut arr[pivot_index + 1..len]);
}

fn partition<T: Ord>(arr: &mut [T]) -> usize {
    let len = arr.len();
    let pivot_index = len - 1;
    let mut i = 0;
    
    for j in 0..pivot_index {
        if arr[j] <= arr[pivot_index] {
            arr.swap(i, j);
            i += 1;
        }
    }
    
    arr.swap(i, pivot_index);
    i
}
```

**Time:** O(n log n) average, O(n²) worst  
**Space:** O(log n) stack

---

## Problem 2: Heap Sort

```rust
pub fn heap_sort<T: Ord>(arr: &mut [T]) {
    let len = arr.len();
    
    // Build max heap
    for i in (0..len / 2).rev() {
        heapify(arr, len, i);
    }
    
    // Extract elements
    for i in (1..len).rev() {
        arr.swap(0, i);
        heapify(arr, i, 0);
    }
}

fn heapify<T: Ord>(arr: &mut [T], n: usize, i: usize) {
    let mut largest = i;
    let left = 2 * i + 1;
    let right = 2 * i + 2;
    
    if left < n && arr[left] > arr[largest] {
        largest = left;
    }
    
    if right < n && arr[right] > arr[largest] {
        largest = right;
    }
    
    if largest != i {
        arr.swap(i, largest);
        heapify(arr, n, largest);
    }
}
```

**Time:** O(n log n)  
**Space:** O(1)

---

## Problem 3: Insertion Sort

```rust
pub fn insertion_sort<T: Ord>(arr: &mut [T]) {
    for i in 1..arr.len() {
        let mut j = i;
        while j > 0 && arr[j - 1] > arr[j] {
            arr.swap(j - 1, j);
            j -= 1;
        }
    }
}
```

**Time:** O(n²)  
**Space:** O(1)

---

## Problem 4: Sort Colors (Dutch National Flag)

```rust
pub fn sort_colors(arr: &mut [i32]) {
    let mut low = 0;
    let mut mid = 0;
    let mut high = arr.len();
    
    while mid < high {
        match arr[mid] {
            0 => {
                arr.swap(low, mid);
                low += 1;
                mid += 1;
            }
            1 => {
                mid += 1;
            }
            2 => {
                high -= 1;
                arr.swap(mid, high);
            }
            _ => mid += 1,
        }
    }
}
```

**Time:** O(n)  
**Space:** O(1)

---

## Problem 5: Find Kth Largest (QuickSelect)

```rust
pub fn find_kth_largest(arr: &mut [i32], k: usize) -> Option<i32> {
    if k > arr.len() {
        return None;
    }
    
    let target = arr.len() - k;
    quick_select(arr, target)
}

fn quick_select(arr: &mut [i32], k: usize) -> Option<i32> {
    if arr.is_empty() {
        return None;
    }
    
    let pivot = partition_for_select(arr);
    
    match pivot.cmp(&k) {
        std::cmp::Ordering::Equal => Some(arr[pivot]),
        std::cmp::Ordering::Greater => quick_select(&mut arr[0..pivot], k),
        std::cmp::Ordering::Less => {
            let new_k = k - pivot - 1;
            quick_select(&mut arr[pivot + 1..], new_k).map(|x| x)
        }
    }
}

fn partition_for_select(arr: &mut [i32]) -> usize {
    let len = arr.len();
    let pivot_index = len - 1;
    let mut i = 0;
    
    for j in 0..pivot_index {
        if arr[j] <= arr[pivot_index] {
            arr.swap(i, j);
            i += 1;
        }
    }
    
    arr.swap(i, pivot_index);
    i
}
```

**Time:** O(n) average, O(n²) worst  
**Space:** O(log n)

---

## Problem 8: Count Inversions

```rust
pub fn count_inversions(arr: &mut [i32]) -> usize {
    if arr.len() <= 1 {
        return 0;
    }
    
    merge_sort_count(arr)
}

fn merge_sort_count(arr: &mut [i32]) -> usize {
    let n = arr.len();
    if n <= 1 {
        return 0;
    }
    
    let mid = n / 2;
    let mut left = arr[..mid].to_vec();
    let mut right = arr[mid..].to_vec();
    
    let mut count = 0;
    count += merge_sort_count(&mut left);
    count += merge_sort_count(&mut right);
    count += merge_and_count(arr, &left, &right);
    
    count
}

fn merge_and_count(arr: &mut [i32], left: &[i32], right: &[i32]) -> usize {
    let (mut i, mut j, mut k) = (0, 0, 0);
    let mut inversions = 0;
    
    while i < left.len() && j < right.len() {
        if left[i] <= right[j] {
            arr[k] = left[i];
            i += 1;
        } else {
            arr[k] = right[j];
            inversions += left.len() - i;  // Count inversions
            j += 1;
        }
        k += 1;
    }
    
    while i < left.len() {
        arr[k] = left[i];
        i += 1;
        k += 1;
    }
    
    while j < right.len() {
        arr[k] = right[j];
        j += 1;
        k += 1;
    }
    
    inversions
}
```

**Time:** O(n log n)  
**Space:** O(n)

---

## Problem 10: Sort by Frequency

```rust
use std::collections::HashMap;

pub fn sort_by_frequency(arr: &mut [i32]) {
    let mut freq_map: HashMap<i32, usize> = HashMap::new();
    
    for &num in arr.iter() {
        *freq_map.entry(num).or_insert(0) += 1;
    }
    
    arr.sort_by(|a, b| {
        let freq_a = freq_map[a];
        let freq_b = freq_map[b];
        
        freq_b.cmp(&freq_a).then(a.cmp(b))
    });
}
```

**Time:** O(n log n)  
**Space:** O(n)

---

## Conceptual Answers

### Problem 11: Which Algorithm?
- Mostly sorted: **Insertion Sort** (O(n) best case)
- Need stable: **Merge Sort**
- Memory constrained: **Heap Sort** (in-place)
- Small dataset: **Insertion Sort** (low overhead)
- Worst-case O(n log n): **Merge/Heap Sort**

### Problem 12: Sorting Stability
Stability preserves relative order of equal elements.

**Matters when:**
- Sorting by multiple criteria
- Maintaining chronological order
- Database queries with secondary sorts

---

## 🧪 Testing

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_quick_sort() {
        let mut arr = [5, 2, 8, 1, 9];
        quick_sort(&mut arr);
        assert_eq!(arr, [1, 2, 5, 8, 9]);
    }
    
    #[test]
    fn test_kth_largest() {
        let mut arr = [3, 2, 1, 5, 6, 4];
        assert_eq!(find_kth_largest(&mut arr, 2), Some(5));
    }
}
```
