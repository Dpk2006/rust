# Lesson 4: Iterator Adaptors

## 🎯 Lazy Evaluation
Methods like `map`, `filter`, and `take` don't do anything until consumed!

```rust
let v1 = vec![1, 2, 3];
let v2 = v1.iter().map(|x| x + 1);  // Nothing happens yet!

// Must consume:
let v2: Vec<_> = v1.iter().map(|x| x + 1).collect();
```

## 🔧 Common Adaptors

### `map` - Transform Each Element
```rust
let v1: Vec<i32> = vec![1, 2, 3];
let v2: Vec<_> = v1.iter().map(|x| x + 1).collect();
assert_eq!(v2, vec![2, 3, 4]);
```

### `filter` - Keep Only Matching Elements
```rust
let v1: Vec<i32> = vec![1, 2, 3, 4];
let v2: Vec<_> = v1.into_iter().filter(|x| x % 2 == 0).collect();
assert_eq!(v2, vec![2, 4]);
```

### `take` - First N Elements
```rust
let v: Vec<_> = (1..=100).take(5).collect();
assert_eq!(v, vec![1, 2, 3, 4, 5]);
```

### `skip` - Skip First N Elements
```rust
let v: Vec<_> = (1..=10).skip(7).collect();
assert_eq!(v, vec![8, 9, 10]);
```

### `enumerate` - Add Index
```rust
let v = vec!["a", "b", "c"];
for (i, val) in v.iter().enumerate() {
    println!("{}: {}", i, val);
}
```

##Chaining Adaptors
```rust
let sum: i32 = vec![1, 2, 3, 4, 5, 6]
    .into_iter()
    .filter(|x| x % 2 == 0)  // Keep even: [2, 4, 6]
    .map(|x| x * x)           // Square: [4, 16, 36]
    .sum();                   // Sum: 56

assert_eq!(sum, 56);
```
