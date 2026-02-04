# Linked Lists - Solutions

## Rust Note
Implementing linked list problems in Rust is infamous for being difficult due to ownership rules. These solutions often use `Option<Box<ListNode>>` or `Option<Rc<RefCell<ListNode>>>` patterns common in LeetCode Rust types.

```rust
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
  pub val: i32,
  pub next: Option<Box<ListNode>>
}

impl ListNode {
  #[inline]
  fn new(val: i32) -> Self {
    ListNode {
      next: None,
      val
    }
  }
}
```

---

## Problem 1: Reverse Linked List

```rust
pub fn reverse_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut prev = None;
    let mut current = head;
    
    while let Some(mut node) = current {
        let next = node.next;
        node.next = prev;
        prev = Some(node);
        current = next;
    }
    
    prev
}
```

---

## Problem 3: Merge Two Sorted Lists

```rust
pub fn merge_two_lists(
    list1: Option<Box<ListNode>>,
    list2: Option<Box<ListNode>>
) -> Option<Box<ListNode>> {
    match (list1, list2) {
        (None, None) => None,
        (Some(n), None) | (None, Some(n)) => Some(n),
        (Some(l1), Some(l2)) => {
            if l1.val <= l2.val {
                Some(Box::new(ListNode {
                    val: l1.val,
                    next: merge_two_lists(l1.next, Some(l2)),
                }))
            } else {
                Some(Box::new(ListNode {
                    val: l2.val,
                    next: merge_two_lists(Some(l1), l2.next),
                }))
            }
        }
    }
}
```

---

## Problem 5: Middle of the Linked List

```rust
pub fn middle_node(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut slow = &head;
    let mut fast = &head;
    
    while fast.is_some() && fast.as_ref().unwrap().next.is_some() {
        slow = &slow.as_ref().unwrap().next;
        fast = &fast.as_ref().unwrap().next.as_ref().unwrap().next;
    }
    
    slow.clone()
}
```

---

## Problem 6: Remove Nth Node From End

```rust
pub fn remove_nth_from_end(head: Option<Box<ListNode>>, n: i32) -> Option<Box<ListNode>> {
    let mut dummy = Box::new(ListNode { val: 0, next: head });
    let mut fast = &dummy.clone();
    let mut slow = &mut dummy;
    
    // Move fast n steps ahead
    for _ in 0..n {
        fast = fast.next.as_ref().unwrap();
    }
    
    // Move both until fast reaches end
    while fast.next.is_some() {
        fast = fast.next.as_ref().unwrap();
        slow = slow.next.as_mut().unwrap();
    }
    
    // Skip the node
    let next = slow.next.as_mut().unwrap().next.take();
    slow.next = next;
    
    dummy.next
}
```

---

## Problem 8: Palindrome Linked List

```rust
pub fn is_palindrome(head: Option<Box<ListNode>>) -> bool {
    let mut values = Vec::new();
    let mut curr = &head;
    
    while let Some(node) = curr {
        values.push(node.val);
        curr = &node.next;
    }
    
    let mut front = 0;
    let mut back = values.len().saturating_sub(1);
    
    while front < back {
        if values[front] != values[back] {
            return false;
        }
        front += 1;
        back -= 1;
    }
    
    true
}
```

---

## Conceptual Answers

1. **Arrays vs Linked Lists:**
   - Use **Arrays** for random access (O(1)) and memory cache locality.
   - Use **Linked Lists** for constant time O(1) insertions/deletions at the beginning (or end with a tail pointer) without shifting elements.

2. **Memory Overhead:** Linked lists need extra memory to store the `next` pointer (and `prev` for doubly linked lists) for every single element.

3. **Rust Difficulty:** Rust's ownership model requires clear owners. Doubly linked lists are notoriously hard because nodes essentially own each other (`next` owns `next_node`, `next_node.prev` owns `current_node`). This creates reference cycles and fights the borrow checker. Solutions often involve `Rc<RefCell<T>>` (runtime borrow checking) or `unsafe` pointers.
