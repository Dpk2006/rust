# Lesson 4: Sync and Send Traits

## 🎯 Marker Traits for Concurrency

### Send Trait
Types that can be **transferred across thread boundaries**.

Almost all types are Send:
- i32, String, Vec, etc. ✅
- Rc<T> ❌ (not thread-safe)

### Sync Trait
Types that are **safe to reference from multiple threads**.

If `&T` is Send, then `T` is Sync.

- i32, String ✅
- RefCell<T>, Rc<T> ❌

## 🔒 Thread Safety Guarantees

```rust
// Arc is Send + Sync
use std::sync::Arc;
use std::thread;

let data = Arc::new(vec![1, 2, 3]);

for _ in 0..3 {
    let data = Arc::clone(&data);
    thread::spawn(move || {
        println!("{:?}", data);  // ✅ Safe!
    });
}
```

## ⚠️ Not Send/Sync
```rust
use std::rc::Rc;

let rc = Rc::new(5);
// thread::spawn(move || {  // ❌ Error: Rc not Send
//     println!("{}", rc);
// });
```

## 🎯 Implementing Send/Sync
Almost never needed - compiler derives automatically!

Only implement manually for:
- Unsafe code
- FFI types
- Custom concurrency primitives

**Rule:** If all fields are Send/Sync, the type is automatically Send/Sync!
