# Chapter 16: Fearless Concurrency

## 🎯 What You'll Learn
- Creating threads with `thread::spawn`
- Message passing with channels
- Shared-state concurrency
- `Sync` and `Send` traits
- `Mutex<T>` and `Arc<T>`

## 📚 Lessons
1. **[Using Threads](./lessons/01_threads.md)**
2. **[Message Passing](./lessons/02_channels.md)**
3. **[Shared-State Concurrency](./lessons/03_mutex.md)**
4. **[Sync and Send Traits](./lessons/04_sync_send.md)**

## 💡 Quick Reference
```rust
// Spawn thread
thread::spawn(|| {
    // code
});

// Send message
let (tx, rx) = mpsc::channel();
tx.send(val).unwrap();

// Shared state
let counter = Arc::new(Mutex::new(0));
```

**Next:** [Chapter 17: OOP Features](../chapter_17_oop/README.md)
