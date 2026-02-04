# Lesson 6: Graceful Shutdown

## 🎯 Implementing Drop for Cleanup

```rust
impl Drop for ThreadPool {
    fn drop(&mut self) {
        println!("Sending terminate message to all workers.");

        for _ in &self.workers {
            self.sender.send(Message::Terminate).unwrap();
        }

        println!("Shutting down all workers.");

        for worker in &mut self.workers {
            println!("Shutting down worker {}", worker.id);

            if let Some(thread) = worker.thread.take() {
                thread.join().unwrap();
            }
        }
    }
}
```

## 📨 Message Enum
```rust
enum Message {
    NewJob(Job),
    Terminate,
}
```

## 🔄 Updated Worker Loop
```rust
impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Message>>>) -> Worker {
        let thread = thread::spawn(move || loop {
            let message = receiver.lock().unwrap().recv().unwrap();

            match message {
                Message::NewJob(job) => {
                    println!("Worker {} got a job; executing.", id);
                    job();
                }
                Message::Terminate => {
                    println!("Worker {} was told to terminate.", id);
                    break;
                }
            }
        });

        Worker {
            id,
            thread: Some(thread),
        }
    }
}
```

## ✅ Clean Shutdown
When the server stops (Ctrl+C or scope ends):
1. Drop trait called on ThreadPool
2. Terminate messages sent to all workers
3. Each worker finishes current job and exits
4. All threads joined gracefully

No abrupt termination, no lost work!
