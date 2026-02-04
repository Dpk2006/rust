# Chapter 16 Quiz: Fearless Concurrency

## Questions 1-20

### Q1: How to spawn a thread?
- A) thread::spawn()
- B) Thread::new()
- C) create_thread()
- D) new_thread()

### Q2: What does join() do?
- A) Waits for thread to finish
- B) Creates thread
- C) Kills thread
- D) Pauses thread

### Q3: Channel type?
- A) mpsc (multiple producer, single consumer)
- B) spmc
- C) mpmc
- D) spsc

### Q4: send() ownership?
- A) Moves value
- B) Borrows value
- C) Copies value
- D) Clones value

### Q5: recv() blocks?
- A) Yes, until message
- B) No, returns immediately
- C) Sometimes
- D) Never

### Q6: Mutex guarantees?
- A) One thread access at a time
- B) Multiple access
- C) No locking
- D) Always accessible

### Q7: Arc is?
- A) Atomic Rc (thread-safe)
- B) Array
- C) Archive
- D) Automatic

### Q8: Arc<Mutex<T>> pattern for?
- A) Shared mutable state across threads
- B) Immutable sharing
- C) Single thread
- D) Message passing

### Q9: Send trait means?
- A) Safe to transfer across threads
- B) Can send messages
- C) Thread-local only
- D) Never cross threads

### Q10: Sync trait means?
- A) Safe to reference from multiple threads
- B) Synchronized access
- C) Single-threaded
- D) Async only

### Q11: Rc is Send?
- A) No
- B) Yes
- C) Sometimes
- D) Depends

### Q12: How prevent deadlock?
- A) Always acquire locks in same order
- B) Use more locks
- C) Never use mutex
- D) Random order

### Q13: try_recv() returns?
- A) Result immediately
- B) Blocks forever
- C) Panics
- D) None

### Q14: move closure with threads?
- A) Transfers ownership to thread
- B) Borrows data
- C) Copies data
- D) References data

### Q15: What's data race?
- A) Concurrent access without synchronization
- B) Fast computation
- C) Thread competition
- D) Normal behavior

### Q16: Rust prevents data races?
- A) Yes, at compile time
- B) No
- C) Only at runtime
- D) Sometimes

### Q17: Channel for?
- A) Message passing between threads
- B) Shared memory
- C) Single thread
- D) Synchronous only

### Q18: Mutex::lock() returns?
- A) LockGuard
- B) Value
- C) Reference
- D) Option

### Q19: When is lock released?
- A) When guard goes out of scope
- B) Manually call unlock
- C) After 1 second
- D) Never

### Q20: Preferred concurrency?
- A) Message passing (channels)
- B) Shared state always
- C) Global variables
- D) Unsafe code

<details>
<summary><b>Answers</b></summary>
All answers: A
**Score:** 18-20: Master 🏆 | 15-17: Great ⭐ | 12-14: Good 📚 | <12: Review 🔄
</details>
