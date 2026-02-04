// Concurrency Demo - Parallel Computation

use std::thread;
use std::sync::{Arc, Mutex};
use std::sync::mpsc;

fn main() {
    println!("=== Threads Demo ===\n");
    
    let handle = thread::spawn(|| {
        for i in 1..5 {
            println!("Thread: {}", i);
        }
    });
    
    handle.join().unwrap();
    
    println!("\n=== Channels Demo ===\n");
    
    let (tx, rx) = mpsc::channel();
    
    thread::spawn(move || {
        tx.send(String::from("Hello from thread")).unwrap();
    });
    
    let msg = rx.recv().unwrap();
    println!("Received: {}", msg);
    
    println!("\n=== Shared State Demo ===\n");
    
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
    
    println!("Final count: {}", *counter.lock().unwrap());
}
