# Chapter 20 Quiz: Final Project

## Questions 1-15

### Q1: TcpListener::bind() does what?
- A) Listens for connections on address
- B) Sends data
- C) Closes connection
- D) Reads data

### Q2: What's HTTP response format?
- A) Status line, headers, blank line, body
- B) Body only
- C) Headers only
- D) Status only

### Q3: Why thread pool?
- A) Limit concurrent threads, reuse
- B) Unlimited threads
- C) Single thread
- D) No threads

### Q4: What's a Job in thread pool?
- A) Box<dyn FnOnce() + Send + 'static>
- B) Function pointer
- C) String
- D) Integer

### Q5: Arc<Mutex<Receiver>> why?
- A) Share receiver among workers
- B) Single owner
- C) No sharing
- D) Immutable only

### Q6: Worker loop breaks when?
- A) Terminate message
- B) Never
- C) After one job
- D) Random

### Q7: Graceful shutdown uses?
- A) Drop trait
- B) Panic
- C) Abort
- D) Kill signal

### Q8: Why Option<JoinHandle>?
- A) To take ownership in drop
- B) Not needed
- C) For cloning
- D) Performance

### Q9: Message enum has?
- A) NewJob and Terminate
- B) Only NewJob
- C) Many variants
- D) None

### Q10: thread::spawn returns?
- A) JoinHandle
- B) Thread
- C) Nothing
- D) Result

### Q11: mpsc stands for?
- A) Multiple producer, single consumer
- B) Multiple process, single core
- C) Main process, sub core
- D) Mutex protected single channel

### Q12: Why Send + 'static?
- A) Thread safety requirements
- B) Performance
- C) Optional
- D) Documentation

### Q13: What's TcpStream?
- A) Connection to client
- B) Server socket
- C) File stream
- D) Memory stream

### Q14: Worker.id used for?
- A) Logging/debugging
- B) Required by Rust
- C) Performance
- D) Thread priority

### Q15: Final project teaches?
- A) All: threads, channels, traits, lifetimes
- B) Only threads
- C) Only HTTP
- D) Only networking

<details>
<summary><b>Answers</b></summary>
All: A
**Score:** 13-15: Project Master 🏆 | 10-12: Great ⭐ | 7-9: Good 📚 | <7: Review 🔄
</details>
