# Sorting Algorithms Theory

## 📚 Overview
Sorting arranges elements in a specific order (ascending/descending).

## ⏱️ Comparison Table

| Algorithm | Best | Average | Worst | Space | Stable? | Online? |
|-----------|------|---------|-------|-------|---------|---------|
| Bubble Sort | O(n) | O(n²) | O(n²) | O(1) | Yes | No |
| Selection Sort | O(n²) | O(n²) | O(n²) | O(1) | No | No |
| Insertion Sort | O(n) | O(n²) | O(n²) | O(1) | Yes | Yes |
| Merge Sort | O(n log n) | O(n log n) | O(n log n) | O(n) | Yes | No |
| Quick Sort | O(n log n) | O(n log n) | O(n²) | O(log n) | No | No |
| Heap Sort | O(n log n) | O(n log n) | O(n log n) | O(1) | No | No |
| Counting Sort | O(n+k) | O(n+k) | O(n+k) | O(k) | Yes | No |
| Radix Sort | O(nk) | O(nk) | O(nk) | O(n+k) | Yes | No |

## 🎯 Algorithm Details

### 1. Bubble Sort
Repeatedly swap adjacent elements if in wrong order.

```rust
fn bubble_sort(arr: &mut [i32]) {
    let n = arr.len();
    for i in 0..n {
        for j in 0..n-i-1 {
            if arr[j] > arr[j+1] {
                arr.swap(j, j+1);
            }
        }
    }
}
```

**Use:** Small datasets, educational purposes  
**Stable:** Yes

### 2. Merge Sort
Divide array, recursively sort,merge sorted halves.

```rust
fn merge_sort(arr: &mut [i32]) {
    if arr.len() <= 1 {
        return;
    }
    
    let mid = arr.len() / 2;
    merge_sort(&mut arr[..mid]);
    merge_sort(&mut arr[mid..]);
    
    let mut temp = arr.to_vec();
    merge(&arr[..mid], &arr[mid..], &mut temp);
    arr.copy_from_slice(&temp);
}
```

**Use:** Linked lists, external sorting, stable sort needed  
**Stable:** Yes

### 3. Quick Sort
Pick pivot, partition around it, recursively sort partitions.

```rust
fn quick_sort(arr: &mut [i32]) {
    if arr.len() <= 1 {
        return;
    }
    
    let pivot_idx = partition(arr);
    quick_sort(&mut arr[..pivot_idx]);
    quick_sort(&mut arr[pivot_idx+1..]);
}
```

**Use:** General purpose, in-place sorting  
**Stable:** No (but can be made stable)

### 4. Heap Sort
Build max heap, repeatedly extract maximum.

**Use:** When O(n log n) worst case + O(1) space needed  
**Stable:** No

### 5. Counting Sort
Count occurrences, calculate positions.

```rust
fn counting_sort(arr: &mut [u32]) {
    if arr.is_empty() {
        return;
    }
    
    let max = *arr.iter().max().unwrap() as usize;
    let mut count = vec![0; max + 1];
    
    for &num in arr.iter() {
        count[num as usize] += 1;
    }
    
    let mut idx = 0;
    for (num, &freq) in count.iter().enumerate() {
        for _ in 0..freq {
            arr[idx] = num as u32;
            idx += 1;
        }
    }
}
```

**Use:** Small range of integers, need O(n) time  
**Stable:** Yes

## 🎓 When to Use

**Bubble/Insertion Sort:**
- Nearly sorted data
- Small datasets (<10 elements)
- Educational purposes

**Merge Sort:**
- Stable sort required
- Linked lists
- External sorting (large datasets)
- Guaranteed O(n log n)

**Quick Sort:**
- Average case performance critical
- In-place sorting
- General purpose (Rust's default)

**Heap Sort:**
- O(1) space required
- Guaranteed O(n log n)
- Top-k elements

**Counting/Radix Sort:**
- Small integer range
- Need O(n) time
-Non-comparison based

## 🚀 Rust's Sort Methods

```rust
let mut vec = vec![3, 1, 4, 1, 5, 9];

vec.sort();              // Unstable, O(n log n)
vec.sort_unstable();     // Faster, may reorder equal elements
vec.sort_by_key(|x| -x); // Custom key function
```

**Rust uses:**
- **sort()**: Stable merge sort
- **sort_unstable()**: Pattern-defeating quicksort (faster)

## 💡 Key Concepts

**Stability:** Equal elements maintain relative order  
**In-place:** O(1) extra space  
**Adaptive:** Faster on partially sorted data  
**Online:** Can sort as data arrives

## Common Problems
1. Sort Colors (Dutch National Flag)
2. Merge k Sorted Lists
3. Sort Characters by Frequency
4. Wiggle Sort
5. Kth Largest Element
