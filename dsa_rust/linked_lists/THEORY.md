# Linked Lists Theory

## 📚 Overview
Linear data structure where elements (nodes) are not stored contiguously. Each node contains data and reference to next node.

## 🔍 Types

### Singly Linked List
```
[Data|Next] -> [Data|Next] -> [Data|None]
```

### Doubly Linked List
```
None <- [Prev|Data|Next] <-> [Prev|Data|Next] -> None
```

### Circular List
Last node points back to first.

## ⏱️ Complexity

| Operation | Array | Linked List |
|-----------|-------|-------------|
| Access | O(1) | O(n) |
| Search | O(n) | O(n) |
| Insert at head | O(n) | O(1) |
| Insert at tail | O(1)* | O(n) or O(1)** |
| Insert middle | O(n) | O(1)*** |
| Delete head | O(n) | O(1) |
| Delete tail | O(1)* | O(n) or O(1)** |
| Delete middle | O(n) | O(1)*** |

*Amortized for dynamic array  
**O(1) if tail pointer maintained  
***O(1) if already at position

## 💾 Space
- Array: O(n) contiguous
- Linked List: O(n) + pointer overhead

## 🎯 Common Patterns

### 1. Two Pointers
**Fast & Slow (Cycle Detection):**
```rust
fn has_cycle(head: Option<Box<ListNode>>) -> bool {
    let mut slow = &head;
    let mut fast = &head;
    
    while fast.is_some() && fast.as_ref().unwrap().next.is_some() {
        slow = &slow.as_ref().unwrap().next;
        fast = &fast.as_ref().unwrap().next.as_ref().unwrap().next;
        
        if slow == fast {
            return true;
        }
    }
    false
}
```

### 2. Reversal
```rust
fn reverse_list(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut prev = None;
    let mut curr = head;
    
    while let Some(mut node) = curr {
        curr = node.next.take();
        node.next = prev;
        prev = Some(node);
    }
    
    prev
}
```

### 3. Merge Two Lists
```rust
fn merge_two_lists(l1: Option<Box<ListNode>>, l2: Option<Box<ListNode>>) 
    -> Option<Box<ListNode>> {
    match (l1, l2) {
        (None, None) => None,
        (Some(n), None) | (None, Some(n)) => Some(n),
        (Some(mut n1), Some(mut n2)) => {
            if n1.val < n2.val {
                n1.next = merge_two_lists(n1.next, Some(n2));
                Some(n1)
            } else {
                n2.next = merge_two_lists(Some(n1), n2.next);
                Some(n2)
            }
        }
    }
}
```

## 🎓 Advantages
- Dynamic size
- Efficient insertions/deletions at known positions
- No wasted space
- Easy to implement stacks/queues

## 🎓 Disadvantages
- No random access
- Extra memory for pointers
- Not cache-friendly
- Can't binary search directly

## 🚀 When to Use

**Use Linked List:**
- Frequent insertions/deletions at head
- Don't know size in advance
- Implement stack/queue
- No random access needed

**Use Array/Vec:**
- Random access required
- Cache performance matters
- Known/bounded size
- Iteration heavy

## Common Problems
1. Reverse Linked List
2. Detect Cycle
3. Merge Two Sorted Lists
4. Remove Nth Node From End
5. Palindrome Linked List
6. Intersection of Two Lists
7. Add Two Numbers (as lists)
8. Copy List with Random Pointer
9. LRU Cache
10. Flatten Multilevel List
