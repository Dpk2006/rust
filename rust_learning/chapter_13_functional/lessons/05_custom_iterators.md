# Lesson 5: Creating Your Own Iterators

## 🎯 The Iterator Trait
```rust
pub trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
    
    // ... many provided methods based on next()
}
```

## 🏗️ Example: Counter
```rust
struct Counter {
    count: u32,
}

impl Counter {
    fn new() -> Counter {
        Counter { count: 0 }
    }
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.count < 5 {
            self.count += 1;
            Some(self.count)
        } else {
            None
        }
    }
}

// Usage
let mut counter = Counter::new();

assert_eq!(counter.next(), Some(1));
assert_eq!(counter.next(), Some(2));
// ...
assert_eq!(counter.next(), Some(5));
assert_eq!(counter.next(), None);
```

## ⚡ Using Iterator Methods
Once you implement `next`, you get all iterator methods for free!

```rust
let sum: u32 = Counter::new()
    .zip(Counter::new().skip(1))  // Pair: (1,2), (2,3), (3,4), (4,5)
    .map(|(a, b)| a * b)           // Products: 2, 6, 12, 20
    .filter(|x| x % 3 == 0)        // Keep divisible by 3: 6, 12
    .sum();                        // Sum: 18

assert_eq!(sum, 18);
```

## 🎓 IntoIterator Trait
Allows `for` loops to work.

```rust
impl IntoIterator for Counter {
    type Item = u32;
    type IntoIter = Counter;  // Self implements Iterator

    fn into_iter(self) -> Self::IntoIter {
        self
    }
}

// Now can use in for loop!
for num in Counter::new() {
    println!("{}", num);
}
```
