# Chapter 20: Final Project - Building a Multithreaded Web Server

## 🎯 What You'll Build
A functional HTTP server with:
- TCP connection handling
- HTTP request parsing
- Thread pool for concurrent requests
- Graceful shutdown

## 📚 Lessons
1. **[Building a Single-Threaded Server](./lessons/01_single_threaded.md)**
2. **[Turning Server Into Library](./lessons/02_refactoring.md)**
3. **[Validating Request and Response](./lessons/03_requests.md)**
4. **[Adding Concurrency](./lessons/04_threadpool.md)**
5. **[Implementing the Thread Pool](./lessons/05_pool_impl.md)**
6. **[Graceful Shutdown](./lessons/06_shutdown.md)**

## 🌟 Final Result
```bash
$ cargo run
Server listening on 127.0.0.1:7878
```

Then visit `http://127.0.0.1:7878` in your browser!

**Previous:** [Chapter 19: Advanced Features](../chapter_19_advanced/README.md)
