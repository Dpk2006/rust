# Lesson 1: Unsafe Rust

## 🎯 Five Unsafe Superpowers

### 1. Dereference Raw Pointers
```rust
let mut num = 5;

let r1 = &num as *const i32;  // Immutable raw pointer
let r2 = &mut num as *mut i32;  // Mutable raw pointer

unsafe {
    println!("r1: {}", *r1);
    println!("r2: {}", *r2);
}
```

### 2. Call Unsafe Functions
```rust
unsafe fn dangerous() {
    // Unsafe code here
}

unsafe {
    dangerous();
}
```

### 3. Access Mutable Static
```rust
static mut COUNTER: u32 = 0;

unsafe {
    COUNTER += 1;
    println!("COUNTER: {}", COUNTER);
}
```

### 4. Implement Unsafe Trait
```rust
unsafe trait Foo {
    // methods
}

unsafe impl Foo for i32 {
    // implementation
}
```

### 5. Access Union Fields
```rust
union IntOrFloat {
    i: i32,
    f: f32,
}

let u = IntOrFloat { i: 42 };
unsafe {
    let i = u.i;
}
```

## ⚠️ When to Use Unsafe
- FFI (Foreign Function Interface)
- Performance-critical code
- Building safe abstractions
- When you know more than the compiler

## 🛡️ Safe Abstractions Over Unsafe
```rust
use std::slice;

fn split_at_mut(slice: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = slice.len();
    let ptr = slice.as_mut_ptr();

    assert!(mid <= len);

    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}
```

**Rule:** Encapsulate unsafe code in safe APIs!
