# Stacks and Queues - Solutions

## Problem 1: Valid Parentheses

```rust
pub fn is_valid(s: String) -> bool {
    let mut stack = Vec::new();
    
    for c in s.chars() {
        match c {
            '(' | '{' | '[' => stack.push(c),
            ')' => if stack.pop() != Some('(') { return false; },
            '}' => if stack.pop() != Some('{') { return false; },
            ']' => if stack.pop() != Some('[') { return false; },
            _ => (),
        }
    }
    
    stack.is_empty()
}
```

---

## Problem 2: Implement Queue using Stacks

```rust
struct MyQueue {
    in_stack: Vec<i32>,
    out_stack: Vec<i32>,
}

impl MyQueue {
    fn new() -> Self {
        MyQueue { in_stack: Vec::new(), out_stack: Vec::new() }
    }
    
    fn push(&mut self, x: i32) {
        self.in_stack.push(x);
    }
    
    fn pop(&mut self) -> i32 {
        self.peek(); // Ensure out_stack has elements
        self.out_stack.pop().unwrap()
    }
    
    fn peek(&mut self) -> i32 {
        if self.out_stack.is_empty() {
            while let Some(x) = self.in_stack.pop() {
                self.out_stack.push(x);
            }
        }
        *self.out_stack.last().unwrap()
    }
    
    fn empty(&self) -> bool {
        self.in_stack.is_empty() && self.out_stack.is_empty()
    }
}
```

---

## Problem 4: Min Stack

```rust
struct MinStack {
    stack: Vec<i32>,
    min_stack: Vec<i32>,
}

impl MinStack {
    fn new() -> Self {
        MinStack { stack: Vec::new(), min_stack: Vec::new() }
    }
    
    fn push(&mut self, val: i32) {
        self.stack.push(val);
        if self.min_stack.is_empty() || val <= *self.min_stack.last().unwrap() {
            self.min_stack.push(val);
        }
    }
    
    fn pop(&mut self) {
        let val = self.stack.pop().unwrap();
        if val == *self.min_stack.last().unwrap() {
            self.min_stack.pop();
        }
    }
    
    fn top(&self) -> i32 {
        *self.stack.last().unwrap()
    }
    
    fn get_min(&self) -> i32 {
        *self.min_stack.last().unwrap()
    }
}
```

---

## Problem 6: Daily Temperatures

```rust
pub fn daily_temperatures(temperatures: Vec<i32>) -> Vec<i32> {
    let mut result = vec![0; temperatures.len()];
    let mut stack: Vec<usize> = Vec::new(); // Stores indices
    
    for (i, &temp) in temperatures.iter().enumerate() {
        while let Some(&idx) = stack.last() {
            if temp > temperatures[idx] {
                let prev_idx = stack.pop().unwrap();
                result[prev_idx] = (i - prev_idx) as i32;
            } else {
                break;
            }
        }
        stack.push(i);
    }
    
    result
}
```

---

## Problem 7: Evaluate Reverse Polish Notation

```rust
pub fn eval_rpn(tokens: Vec<String>) -> i32 {
    let mut stack = Vec::new();
    
    for token in tokens {
        if let Ok(num) = token.parse::<i32>() {
            stack.push(num);
        } else {
            let b = stack.pop().unwrap();
            let a = stack.pop().unwrap();
            let res = match token.as_str() {
                "+" => a + b,
                "-" => a - b,
                "*" => a * b,
                "/" => a / b,
                _ => 0,
            };
            stack.push(res);
        }
    }
    
    stack[0]
}
```

---

## Conceptual Answers

1. **Stack Overflow:** Occurs when the stack memory is exceeded, usually by infinite recursion or allocating huge variables on the stack.
2. **Recursion vs Stack:** Any recursive algorithm uses the system call stack. It can always be rewritten iteratively using an explicit Stack data structure.
3. **Deque:** A "Double-Ended Queue". Allows insertion and deletion from both the front and the back in O(1). Useful for sliding window problems, palindrome checking, etc.
