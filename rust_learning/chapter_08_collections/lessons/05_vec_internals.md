# Lesson 5: Memory & Performance - Vec usage

## 🧠 How Vectors Work Internally
A `Vec<T>` is a struct with 3 fields:
1. **Pointer:** To the data on the Heap.
2. **Length:** Number of elements currently used.
3. **Capacity:** Total space reserved in memory.

```rust
struct Vec<T> {
    ptr: *mut T,
    cap: usize,
    len: usize,
}
```
**Size on stack:** 3 * usize (24 bytes on 64-bit OS).

## 🚀 Reallocation Strategy
When you `push` and `len == cap`:
1. Rust allocates a **new** array (usually double range).
2. It **moves** all elements to the new location.
3. It deallocates the old array.

**Optimization:** If you know the size, reserve it!
```rust
let mut v = Vec::with_capacity(1000000); // 1 allocation
// vs
let mut v = Vec::new(); // Many reallocations while pushing
```

## 🏗️ `vec!` Macro internals
`vec![1, 2, 3]` is syntactic sugar roughly expanding to:
```rust
{
    let mut temp = Vec::new();
    temp.push(1);
    temp.push(2);
    temp.push(3);
    temp
}
```

## 🤠 Zero-Cost Abstractions
Iterating a vector (`for x in &v`) compiles down to pointer arithmetic, same as C++. Fast!
