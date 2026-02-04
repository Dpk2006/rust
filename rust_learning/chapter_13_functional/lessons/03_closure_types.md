# Lesson 3: Closure Type Inference

## 🎯 No Type Annotations Needed (Usually)
Unlike functions, closures can infer types.

```rust
// Function - requires types
fn  add_one_fn   (x: u32) -> u32 { x + 1 }

// Closure - types inferred
let add_one_closure = |x|             { x + 1 };
```

## 🔒 Type Lock-In
Once a closure is called, its parameter types are locked.

```rust
let example_closure = |x| x;

let s = example_closure(String::from("hello"));  // Type is now String
// let n = example_closure(5);  // ❌ Error: expected String, found integer
```

## 🏭 Closure Traits: Fn, FnMut, FnOnce

Every closure implements **at least one** of these traits:

1. **`FnOnce`**: Can be called once (consumes captured variables)
2. **`FnMut`**: Can be called multiple times, mutates captured values
3. **`Fn`**: Can be called multiple times, only borrows immutably

**Hierarchy:**
```
All closures implement FnOnce
↓
Some also implement FnMut
↓
Some also implement Fn
```

##Example with Generic Function
```rust
fn apply<F>(f: F, value: i32) -> i32
where
    F: Fn(i32) -> i32,  // Closure must implement Fn
{
    f(value)
}

let double = |x| x * 2;
assert_eq!(apply(double, 5), 10);
```
