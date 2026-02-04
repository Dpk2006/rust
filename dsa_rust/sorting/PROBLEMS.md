# Sorting Algorithms - Practice Problems

## 🎯 Implementation Problems

### Problem 1: Quick Sort
**Difficulty:** Medium-Hard  
**Time Complexity:** O(n log n) average, O(n²) worst

**Problem:**
Implement Quick Sort algorithm.

**Hints:**
- Choose pivot (last element is common)
- Partition around pivot
- Recursively sort left and right

---

### Problem 2: Heap Sort
**Difficulty:** Hard  
**Time Complexity:** O(n log n)

**Problem:**
Implement Heap Sort using binary heap.

**Hints:**
- Build max heap
- Repeatedly extract max
- Place at end

---

### Problem 3: Insertion Sort
**Difficulty:** Easy-Medium  
**Time Complexity:** O(n²)

**Problem:**
Implement Insertion Sort.

**Hints:**
- Build sorted array one element at a time
- Insert each element in correct position

---

## 🔥 Application Problems

### Problem 4: Sort Colors (Dutch National Flag)
**Difficulty:** Medium  
**Time Complexity:** O(n)

**Problem:**
Sort array with only 0s, 1s, and 2s in one pass.

**Example:**
```
Input: [2, 0, 2, 1, 1, 0]
Output: [0, 0, 1, 1, 2, 2]
```

---

### Problem 5: Find Kth Largest Element
**Difficulty:** Medium  
**Time Complexity:** O(n) average

**Problem:**
Find the kth largest element without fully sorting.

**Example:**
```
Input: [3, 2, 1, 5, 6, 4], k = 2
Output: 5
```

**Hints:**
- Use QuickSelect algorithm
- Partition like QuickSort

---

### Problem 6: Merge K Sorted Lists
**Difficulty:** Hard  
**Time Complexity:** O(n log k)

**Problem:**
Merge k sorted arrays into one.

**Example:**
```
Input: [[1, 4, 5], [1, 3, 4], [2, 6]]
Output: [1, 1, 2, 3, 4, 4, 5, 6]
```

---

### Problem 7: Sort Nearly Sorted Array
**Difficulty:** Medium  
**Time Complexity:** O(n log k)

**Problem:**
Sort an array where each element is at most k positions away from its target.

**Hints:**
- Use min heap of size k
- Process elements one by one

---

### Problem 8: Count Inversions
**Difficulty:** Medium-Hard  
**Time Complexity:** O(n log n)

**Problem:**
Count number of inversions (i < j but arr[i] > arr[j]).

**Example:**
```
Input: [2, 3, 8, 6, 1]
Output: 5 inversions
```

**Hints:**
- Modify merge sort
- Count while merging

---

### Problem 9: Custom Comparator Sort
**Difficulty:** Medium

**Problem:**
Sort array of strings by length, then alphabetically.

**Example:**
```
Input: ["abc", "a", "ab", "b"]
Output: ["a", "b", "ab", "abc"]
```

---

### Problem 10: Sort by Frequency
**Difficulty:** Medium

**Problem:**
Sort array by frequency of elements (descending).

**Example:**
```
Input: [1, 1, 2, 2, 2, 3]
Output: [2, 2, 2, 1, 1, 3]
```

---

## 💪 Analysis Problems

### Problem 11: Which Sorting Algorithm?

**Given these constraints, which algorithm?**

a) Mostly sorted data → **Answer:** Insertion Sort  
b) Need stable sort → **Answer:** Merge Sort  
c) Memory constrained → **Answer:** Heap Sort  
d) Small dataset → **Answer:** Insertion Sort  
e) Need worst-case O(n log n) → **Answer:** Merge/Heap Sort

---

### Problem 12: Sorting Stability

**Problem:**
Explain why stability matters. Give an example where it's crucial.

**Example:**
```
Input: [(Alice, 25), (Bob, 25), (Charlie, 30)]
Sort by age (stable): [(Alice, 25), (Bob, 25), (Charlie, 30)]
Sort by age (unstable): Could be [(Bob, 25), (Alice, 25), (Charlie, 30)]
```

---

## 📝 Conceptual Questions

1. **Time Complexity:** Which sorting algorithms are O(n log n)?
2. **Space Complexity:** Which sorting algorithms are in-place?
3. **Stability:** Which sorting algorithms are stable?
4. **Best Case:** When does Quick Sort perform worst?
5. **Practical:** Why is Merge Sort preferred for linked lists?

---

**Solutions:** See [SOLUTIONS.md](./SOLUTIONS.md)
