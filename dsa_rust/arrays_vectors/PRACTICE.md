# Arrays & Vectors - Practice Problems (Unsolved)

## Easy (1-8)

### 1. Two Sum
Given array and target, find two numbers that add up to target.
```rust
fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
    // Your code here
}
```
**Hint:** Use HashMap for O(n) solution

### 2. Remove Duplicates from Sorted Array
Modify array in-place, return new length.
```rust
fn remove_duplicates(nums: &mut Vec<i32>) -> i32 {
    // Your code here
}
```
**Hint:** Two pointers

### 3. Best Time to Buy/Sell Stock
Find maximum profit from one transaction.
```rust
fn max_profit(prices: Vec<i32>) -> i32 {
    // Your code here
}
```
**Hint:** Track minimum price seen so far

### 4. Contains Duplicate
Check if array has duplicates.
```rust
fn contains_duplicate(nums: Vec<i32>) -> bool {
    // Your code here
}
```
**Hint:** HashSet

### 5. Maximum Subarray (Kadane's)
Find contiguous subarray with largest sum.
```rust
fn max_subarray(nums: Vec<i32>) -> i32 {
    // Your code here
}
```
**Hint:** Dynamic programming, track current max

### 6. Merge Sorted Arrays
Merge nums2 into nums1 (has enough space).
```rust
fn merge(nums1: &mut Vec<i32>, m: i32, nums2: &mut Vec<i32>, n: i32) {
    // Your code here
}
```
**Hint:** Start from end, work backwards

### 7. Move Zeroes
Move all 0's to end, maintain order.
```rust
fn move_zeroes(nums: &mut Vec<i32>) {
    // Your code here
}
```
**Hint:** Two pointers, snowball

### 8. Find All Numbers Disappeared
Find all numbers [1, n] that don't appear.
```rust
fn find_disappeared_numbers(nums: Vec<i32>) -> Vec<i32> {
    // Your code here
}
```
**Hint:** Mark visited indices as negative

## Medium (9-15)

### 9. Product of Array Except Self
Return array where output[i] = product of all except nums[i]. No division!
```rust
fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
    // Your code here
}
```
**Hint:** Prefix and suffix products

### 10. Container With Most Water
Find two lines that form container with maximum water.
```rust
fn max_area(height: Vec<i32>) -> i32 {
    // Your code here
}
```
**Hint:** Two pointers from ends

### 11. 3Sum
Find all unique triplets that sum to zero.
```rust
fn three_sum(nums: Vec<i32>) -> Vec<Vec<i32>> {
    // Your code here
}
```
**Hint:** Sort + two pointers for each element

### 12. Next Permutation
Find next lexicographically greater permutation.
```rust
fn next_permutation(nums: &mut Vec<i32>) {
    // Your code here
}
```
**Hint:** Find pivot, find successor, reverse suffix

### 13. Search in Rotated Sorted Array
Search in rotated sorted array in O(log n).
```rust
fn search(nums: Vec<i32>, target: i32) -> i32 {
    // Your code here
}
```
**Hint:** Modified binary search

### 14. Find Minimum in Rotated Sorted Array
Find minimum element.
```rust
fn find_min(nums: Vec<i32>) -> i32 {
    // Your code here
}
```
**Hint:** Binary search on sorted half

### 15. Maximum Product Subarray
Find contiguous subarray with largest product.
```rust
fn max_product(nums: Vec<i32>) -> i32 {
    // Your code here
}
```
**Hint:** Track both max and min (negatives!)

## Hard (16-20)

### 16. Trapping Rain Water
Calculate how much water can be trapped.
```rust
fn trap(height: Vec<i32>) -> i32 {
    // Your code here
}
```
**Hint:** Two pointers or DP, track left/right max

### 17. First Missing Positive
Find smallest missing positive integer. O(n) time, O(1) space.
```rust
fn first_missing_positive(nums: Vec<i32>) -> i32 {
    // Your code here
}
```
**Hint:** Use array indices as hash, mark presence

### 18. Median of Two Sorted Arrays
Find median in O(log(min(m,n))).
```rust
fn find_median_sorted_arrays(nums1: Vec<i32>, nums2: Vec<i32>) -> f64 {
    // Your code here
}
```
**Hint:** Binary search on partition

### 19. Longest Consecutive Sequence
Find length of longest consecutive elements. O(n) time.
```rust
fn longest_consecutive(nums: Vec<i32>) -> i32 {
    // Your code here
}
```
**Hint:** HashSet, only start from sequence beginning

### 20. Sliding Window Maximum
Find maximum in each sliding window of size k.
```rust
fn max_sliding_window(nums: Vec<i32>, k: i32) -> Vec<i32> {
    // Your code here
}
```
**Hint:** Monotonic deque

---

**Test your solutions against the test cases in `tests/` or compare with `SOLUTIONS.md`!**
