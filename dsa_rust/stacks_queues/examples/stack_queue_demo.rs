// Stack and Queue Demo
use stacks_queues::{Stack, Queue};

fn main() {
    println!("=== Stack (LIFO) Demo ===\n");
    
    let mut stack = Stack::new();
    
    println!("Pushing: 1, 2, 3, 4, 5");
    for i in 1..=5 {
        stack.push(i);
    }
    
    println!("Popping (LIFO - Last In, First Out):");
    while let Some(val) = stack.pop() {
        println!("  {}", val);
    }
    
    println!("\n=== Queue (FIFO) Demo ===\n");
    
    let mut queue = Queue::new();
    
    println!("Enqueueing: 1, 2, 3, 4, 5");
    for i in 1..=5 {
        queue.enqueue(i);
    }
    
    println!("Dequeuing (FIFO - First In, First Out):");
    while let Some(val) = queue.dequeue() {
        println!("  {}", val);
    }
    
    println!("\n💡 Use Cases:");
    println!("   Stack: Undo/Redo, Expression evaluation, DFS");
    println!("   Queue: Task scheduling, BFS, Print queue");
    
    println!("\n✅ Different structures for different needs!");
}
