# Lesson 1: Using Threads to Run Code Simultaneously

## 🎯 Creating Threads
```rust
use std::thread;
use std::time::Duration;

fn main() {
    thread::spawn(|| {
        for i in 1..10 {
            println!("hi number {} from spawned thread!", i);
            thread::sleep(Duration::from_millis(1));
        }
    });

    for i in 1..5 {
        println!("hi number {} from main thread!", i);
        thread::sleep(Duration::from_millis(1));
    }
}
```

**Problem:** Main thread ends → spawned thread stops!

## ⏳ Waiting with `join`
```rust
let handle = thread::spawn(|| {
    for i in 1..10 {
        println!("hi number {} from spawned thread!", i);
    }
});

for i in 1..5 {
    println!("hi number {} from main thread!", i);
}

handle.join().unwrap();  // Wait for thread to finish
```

## 🔒 Using `move` Closures
```rust
let v = vec![1, 2, 3];

let handle = thread::spawn(move || {
    println!("Here's a vector: {:?}", v);
});

// println!("{:?}", v);  // ❌ Error: value moved

handle.join().unwrap();
```

**Why `move`?** Thread might outlive the scope where `v` was created!

## 🎯 Key Points
- Main thread ending kills all spawned threads
- Use `join()` to wait
- Use `move` to transfer ownership to thread
- Rust prevents data races at compile time!
