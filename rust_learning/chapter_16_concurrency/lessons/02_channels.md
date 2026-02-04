# Lesson 2: Message Passing with Channels

## 🎯 Philosophy
> Do not communicate by sharing memory; instead, share memory by communicating.

## 📡 Creating a Channel
```rust
use std::sync::mpsc;  // Multiple Producer, Single Consumer
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let val = String::from("hi");
        tx.send(val).unwrap();
    });

    let received = rx.recv().unwrap();
    println!("Got: {}", received);
}
```

## 📨 Sending Multiple Values
```rust
let (tx, rx) = mpsc::channel();

thread::spawn(move || {
    let vals = vec![
        String::from("hi"),
        String::from("from"),
        String::from("thread"),
    ];

    for val in vals {
        tx.send(val).unwrap();
        thread::sleep(Duration::from_secs(1));
    }
});

for received in rx {  // rx is an iterator!
    println!("Got: {}", received);
}
```

## 🔀 Multiple Producers
```rust
let (tx, rx) = mpsc::channel();

let tx1 = tx.clone();  // Clone transmitter
thread::spawn(move || {
    tx.send(String::from("hi from first")).unwrap();
});

thread::spawn(move || {
    tx1.send(String::from("hi from second")).unwrap();
});

for received in rx {
    println!("Got: {}", received);
}
```

## ⚖️ `recv` vs `try_recv`
- `recv()`: Blocks until message arrives
- `try_recv()`: Returns immediately with `Result`
