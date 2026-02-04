# Stacks & Queues Theory

## 📚 Stack (LIFO - Last In First Out)

Like a stack of plates - last added is first removed.

### Operations
- **push(x):** O(1) - Add to top
- **pop():** O(1) - Remove from top
- **peek/top():** O(1) - View top
- **is_empty():** O(1)

### Implementation
```rust
struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    fn push(&mut self, item: T) {
        self.items.push(item);
    }
    
    fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }
}
```

### Use Cases
- Function call stack
- Undo mechanisms
- Expression evaluation
- Backtracking (DFS)
- Browser history

---

## 📚 Queue (FIFO - First In First Out)

Like a line at store - first in line is first served.

### Operations
- **enqueue(x):** O(1) - Add to rear
- **dequeue():** O(1) - Remove from front
- **peek/front():** O(1) - View front
- **is_empty():** O(1)

### Implementation
```rust
use std::collections::VecDeque;

struct Queue<T> {
    items: VecDeque<T>,
}

impl<T> Queue<T> {
    fn enqueue(&mut self, item: T) {
        self.items.push_back(item);
    }
    
    fn dequeue(&mut self) -> Option<T> {
        self.items.pop_front()
    }
}
```

### Use Cases
- BFS traversal
- Task scheduling
- Print spooler
- Buffering (IO, network)
- Level-order tree traversal

---

## 🎯 Common Patterns

### 1. Monotonic Stack
Stack maintaining increasing/decreasing order.

**Next Greater Element:**
```rust
fn next_greater(nums: &[i32]) -> Vec<i32> {
    let mut result = vec![-1; nums.len()];
    let mut stack = Vec::new();
    
    for (i, &num) in nums.iter().enumerate() {
        while !stack.is_empty() && nums[*stack.last().unwrap()] < num {
            let idx = stack.pop().unwrap();
            result[idx] = num;
        }
        stack.push(i);
    }
    
    result
}
```

### 2. Using Stack for Parentheses
```rust
fn is_valid(s: &str) -> bool {
    let mut stack = Vec::new();
    
    for ch in s.chars() {
        match ch {
            '(' | '[' | '{' => stack.push(ch),
            ')' => if stack.pop() != Some('(') { return false; },
            ']' => if stack.pop() != Some('[') { return false; },
            '}' => if stack.pop() != Some('{') { return false; },
            _ => {}
        }
    }
    
    stack.is_empty()
}
```

### 3. Queue for BFS
```rust
use std::collections::VecDeque;

fn bfs(graph: &Graph, start: i32) {
    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();
    
    queue.push_back(start);
    visited.insert(start);
    
    while let Some(node) = queue.pop_front() {
        println!("{}", node);
        
        for &neighbor in graph.get(&node).unwrap() {
            if !visited.contains(&neighbor) {
                visited.insert(neighbor);
                queue.push_back(neighbor);
            }
        }
    }
}
```

## 🔄 Variants

### Priority Queue (Heap)
Elements dequeued by priority, not FIFO.

```rust
use std::collections::BinaryHeap;

let mut pq = BinaryHeap::new();  // Max heap by default
pq.push(3);
pq.push(1);
pq.push(5);
assert_eq!(pq.pop(), Some(5));  // Highest priority first
```

### Deque (Double-Ended Queue)
Can add/remove from both ends.

```rust
use std::collections::VecDeque;

let mut deque = VecDeque::new();
deque.push_front(1);  // Add to front
deque.push_back(2);   // Add to back
```

## Common Problems

**Stack:**
1. Valid Parentheses
2. Min Stack
3. Evaluate Reverse Polish Notation
4. Next Greater Element
5. Daily Temperatures
6. Largest Rectangle in Histogram
7. Decode String

**Queue:**
1. Implement Queue using Stacks
2. Design Circular Queue
3. Number of Recent Calls
4. Task Scheduler
5. Sliding Window Maximum

**Deque:**
1. Sliding Window Maximum
2. Max of All Subarrays of Size K
