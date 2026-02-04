# Binary Search Trees - Solutions

## Definition

```rust
// Standard Node definition for these problems
#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Box<TreeNode>>,
    pub right: Option<Box<TreeNode>>,
}

impl TreeNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        TreeNode {
            val,
            left: None,
            right: None,
        }
    }
}
```

---

## Problem 2: Validate BST

```rust
use std::cell::RefCell;
use std::rc::Rc;

pub fn is_valid_bst(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
    validate(root.as_ref(), None, None)
}

fn validate(
    node: Option<&Rc<RefCell<TreeNode>>>,
    min: Option<i32>,
    max: Option<i32>
) -> bool {
    match node {
        None => true,
        Some(n) => {
            let val = n.borrow().val;
            
            if let Some(min_val) = min {
                if val <= min_val { return false; }
            }
            if let Some(max_val) = max {
                if val >= max_val { return false; }
            }
            
            validate(n.borrow().left.as_ref(), min, Some(val)) &&
            validate(n.borrow().right.as_ref(), Some(val), max)
        }
    }
}
```

---

## Problem 4: Convert Sorted Array to BST

```rust
pub fn sorted_array_to_bst(nums: Vec<i32>) -> Option<Rc<RefCell<TreeNode>>> {
    if nums.is_empty() {
        return None;
    }
    
    let mid = nums.len() / 2;
    let root = Rc::new(RefCell::new(TreeNode::new(nums[mid])));
    
    root.borrow_mut().left = sorted_array_to_bst(nums[0..mid].to_vec());
    root.borrow_mut().right = sorted_array_to_bst(nums[mid+1..].to_vec());
    
    Some(root)
}
```

---

## Problem 5: Lowest Common Ancestor (LCA)

```rust
pub fn lowest_common_ancestor(
    root: Option<Rc<RefCell<TreeNode>>>,
    p: Option<Rc<RefCell<TreeNode>>>,
    q: Option<Rc<RefCell<TreeNode>>>
) -> Option<Rc<RefCell<TreeNode>>> {
    let p_val = p.unwrap().borrow().val;
    let q_val = q.unwrap().borrow().val;
    let mut curr = root;
    
    while let Some(node) = curr.clone() {
        let parent_val = node.borrow().val;
        
        if p_val > parent_val && q_val > parent_val {
            curr = node.borrow().right.clone();
        } else if p_val < parent_val && q_val < parent_val {
            curr = node.borrow().left.clone();
        } else {
            return Some(node);
        }
    }
    None
}
```

---

## Problem 6: Kth Smallest Element

```rust
pub fn kth_smallest(root: Option<Rc<RefCell<TreeNode>>>, k: i32) -> i32 {
    let mut stack = Vec::new();
    let mut curr = root;
    let mut k = k;
    
    loop {
        while let Some(node) = curr {
            stack.push(node.clone());
            curr = node.borrow().left.clone();
        }
        
        curr = stack.pop();
        if let Some(node) = curr {
            k -= 1;
            if k == 0 {
                return node.borrow().val;
            }
            curr = node.borrow().right.clone();
        } else {
            break;
        }
    }
    -1
}
```

---

## Problem 9: Level Order Traversal

```rust
use std::collections::VecDeque;

pub fn level_order(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<Vec<i32>> {
    let mut result = Vec::new();
    if root.is_none() {
        return result;
    }
    
    let mut queue = VecDeque::new();
    queue.push_back(root.unwrap());
    
    while !queue.is_empty() {
        let level_size = queue.len();
        let mut current_level = Vec::new();
        
        for _ in 0..level_size {
            let node = queue.pop_front().unwrap();
            current_level.push(node.borrow().val);
            
            if let Some(left) = &node.borrow().left {
                queue.push_back(left.clone());
            }
            if let Some(right) = &node.borrow().right {
                queue.push_back(right.clone());
            }
        }
        result.push(current_level);
    }
    
    result
}
```

---

## Conceptual Answers

1. **BST vs Binary Tree:** In a BST, for every node, left child < node < right child. A regular binary tree has no ordering constraint.
2. **Complexity:** 
   - **Balanced:** Height is log(n) -> operations are O(log n).
   - **Skewed:** Height is n (like a linked list) -> operations are O(n).
3. **Balancing Algorithms:** AVL Trees, Red-Black Trees.
4. **Traversal:** **In-order traversal** (Left -> Root -> Right) yields sorted values in a BST.
