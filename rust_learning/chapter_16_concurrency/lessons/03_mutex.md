# Lesson 3: Shared-State Concurrency with Mutex

## 🔒 Mutex<T>
**Mut**ual **Ex**clusion - only one thread can access data at a time.

```rust
use std::sync::Mutex;

fn main() {
    let m = Mutex::new(5);

    {
        let mut num = m.lock().unwrap();  // Acquire lock
        *num = 6;
    }  // Lock released when num goes out of scope

    println!("m = {:?}", m);
}
```

## 🌐 Sharing Between Threads
Problem: `Mutex<T>` isn't `Clone`, and we need multiple ownership!

**Solution:** `Arc<T>` - Atomic Reference Counting (thread-safe `Rc<T>`)

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Result: {}", *counter.lock().unwrap());  // 10
}
```

## ⚠️ Deadlock Risk
```rust
let lock1 = mutex1.lock().unwrap();
let lock2 = mutex2.lock().unwrap();  // If another thread locks in reverse order → deadlock!
```

**Prevention:** Always acquire locks in the same order.

## 🎯 Arc<Mutex<T>> Pattern
This is the standard pattern for shared mutable state in Rust:
- `Arc`: Multiple ownership (thread-safe)
- `Mutex`: Mutable access (one at a time)
