# Arrays & Vectors - Practice Problems

## 🎯 Easy Problems (1-5)

### Problem 1: Find Maximum Element
**Difficulty:** Easy  
**Time Complexity:** O(n)

**Problem:**
Write a function that finds the maximum element in an array.

**Example:**
```
Input: [1, 5, 3, 9, 2]
Output: 9
```

**Hints:**
- Iterate through array
- Keep track of max seen so far
- Handle empty array case

---

### Problem 2: Reverse Array In-Place
**Difficulty:** Easy  
**Time Complexity:** O(n)

**Problem:**
Reverse an array in place using two pointers.

**Example:**
```
Input: [1, 2, 3, 4, 5]
Output: [5, 4, 3, 2, 1]
```

**Hints:**
- Use two pointers (left and right)
- Swap elements
- Move pointers toward center

---

### Problem 3: Sum of Array
**Difficulty:** Easy  
**Time Complexity:** O(n)

**Problem:**
Calculate the sum of all elements in an array.

**Example:**
```
Input: [1, 2, 3, 4, 5]
Output: 15
```

---

### Problem 4: Find Second Largest
**Difficulty:** Easy-Medium  
**Time Complexity:** O(n)

**Problem:**
Find the second largest element in an array.

**Example:**
```
Input: [1, 5, 3, 9, 2]
Output: 5
```

**Hints:**
- Keep track of largest and second largest
- Single pass through array

---

### Problem 5: Remove Duplicates
**Difficulty:** Medium  
**Time Complexity:** O(n)

**Problem:**
Remove duplicates from a sorted array in-place.

**Example:**
```
Input: [1, 1, 2, 2, 3, 4, 4]
Output: [1, 2, 3, 4]
```

**Hints:**
- Use two pointers
- Only keep unique elements

---

## 🔥 Medium Problems (6-10)

### Problem 6: Rotate Array
**Difficulty:** Medium  
**Time Complexity:** O(n)

**Problem:**
Rotate an array to the right by k positions.

**Example:**
```
Input: [1, 2, 3, 4, 5], k = 2
Output: [4, 5, 1, 2, 3]
```

**Hints:**
- Reverse entire array
- Reverse first k elements
- Reverse remaining elements

---

### Problem 7: Two Sum
**Difficulty:** Medium  
**Time Complexity:** O(n)

**Problem:**
Find two numbers in array that add up to target.

**Example:**
```
Input: [2, 7, 11, 15], target = 9
Output: [0, 1] (indices)
```

**Hints:**
- Use HashMap to store seen numbers
- Check if complement exists

---

### Problem 8: Move Zeros
**Difficulty:** Medium  
**Time Complexity:** O(n)

**Problem:**
Move all zeros to the end while maintaining order of other elements.

**Example:**
```
Input: [0, 1, 0, 3, 12]
Output: [1, 3, 12, 0, 0]
```

---

### Problem 9: Contains Duplicate
**Difficulty:** Medium  
**Time Complexity:** O(n)

**Problem:**
Check if array contains any duplicates.

**Example:**
```
Input: [1, 2, 3, 1]
Output: true
```

---

### Problem 10: Merge Sorted Arrays
**Difficulty:** Medium  
**Time Complexity:** O(n + m)

**Problem:**
Merge two sorted arrays into one sorted array.

**Example:**
```
Input: [1, 3, 5], [2, 4, 6]
Output: [1, 2, 3, 4, 5, 6]
```

---

## 💪 Hard Problems (11-15)

### Problem 11: Maximum Subarray Sum (Kadane's)
**Difficulty:** Hard  
**Time Complexity:** O(n)

**Problem:**
Find the contiguous subarray with the largest sum.

**Example:**
```
Input: [-2, 1, -3, 4, -1, 2, 1, -5, 4]
Output: 6 (subarray [4, -1, 2, 1])
```

---

### Problem 12: Product Except Self
**Difficulty:** Hard  
**Time Complexity:** O(n), Space: O(1)

**Problem:**
Return array where output[i] is product of all elements except nums[i].

**Example:**
```
Input: [1, 2, 3, 4]
Output: [24, 12, 8, 6]
```

---

### Problem 13: Find Missing Number
**Difficulty:** Medium-Hard  
**Time Complexity:** O(n)

**Problem:**
Find the missing number in array containing n distinct numbers in range [0, n].

**Example:**
```
Input: [3, 0, 1]
Output: 2
```

---

### Problem 14: Sliding Window Maximum
**Difficulty:** Hard  
**Time Complexity:** O(n)

**Problem:**
Find maximum in each sliding window of size k.

**Example:**
```
Input: [1, 3, -1, -3, 5, 3, 6, 7], k = 3
Output: [3, 3, 5, 5, 6, 7]
```

---

### Problem 15: Trapping Rain Water
**Difficulty:** Hard  
**Time Complexity:** O(n)

**Problem:**
Calculate how much water can be trapped after raining.

**Example:**
```
Input: [0, 1, 0, 2, 1, 0, 1, 3, 2, 1, 2, 1]
Output: 6
```

---

## 📝 How to Practice

1. **Understand the problem** - Read carefully
2. **Think of approach** - Before coding
3. **Consider edge cases** - Empty array, single element
4. **Write solution** - In `src/lib.rs`
5. **Test thoroughly** - Add tests
6. **Optimize** - Can you do better?

---

**Solutions:** See [SOLUTIONS.md](./SOLUTIONS.md)
