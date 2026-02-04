# Lesson 4: Adding Concurrency with Thread Pool

## 🎯 The Problem
Current server handles one request at a time. A slow request blocks everyone!

## 💡 Thread Pool Pattern
Pre-create a pool of threads, reuse them for requests.

**Why not spawn a thread per request?**
- DOS attack: spawn millions of threads → crash
- Thread creation is expensive

## 🏗️ Designing ThreadPool
```rust
pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: mpsc::Sender<Job>,
}

impl ThreadPool {
    pub fn new(size: usize) -> ThreadPool {
        // Create workers
    }

    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        // Send job to worker
    }
}
```

## 🛠️ Using ThreadPool
```rust
use std::net::TcpListener;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    let pool = ThreadPool::new(4);  // 4 worker threads

    for stream in listener.incoming() {
        let stream = stream.unwrap();

        pool.execute(|| {
            handle_connection(stream);
        });
    }
}
```

Now multiple requests can be handled concurrently!
