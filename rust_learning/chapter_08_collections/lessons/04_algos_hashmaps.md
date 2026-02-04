# Lesson 4: DSA with HashMaps

## 🎯 The Power of O(1)
Arrays are O(n) to search.
HashMaps are **O(1)** (average) to search. This is huge.

## 🔑 Two Sum Problem
Find two numbers that add up to a target.

**Brute Force (Nested Loops):**
- Check every pair.
- Complexity: **O(n²)**. Slow.

**HashMap Approach:**
- Store numbers we've seen: `Map<Value, Index>`
- Complexity: **O(n)**. Fast.

```rust
use std::collections::HashMap;

fn two_sum(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    let mut unseen = HashMap::new();
    
    for (i, &num) in nums.iter().enumerate() {
        let complement = target - num;
        
        if let Some(&index) = unseen.get(&complement) {
            return Some((index, i));
        }
        
        unseen.insert(num, i);
    }
    None
}
```
This is why `std::collections` is vital for DSA interview questions!
