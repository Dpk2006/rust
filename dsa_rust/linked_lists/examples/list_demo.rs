// Linked List Demo
use linked_lists::LinkedList;

fn main() {
    println!("=== Linked List Demo ===\n");
    
    let mut list = LinkedList::new();
    
    println!("1. Pushing elements: 1, 2, 3");
    list.push(1);
    list.push(2);
    list.push(3);
    
    println!("   List: 3 -> 2 -> 1 -> None");
    
    println!("\n2. Peeking:");
    if let Some(top) = list.peek() {
        println!("   Top element: {}", top);
    }
    
    println!("\n3. Popping elements:");
    while let Some(val) = list.pop() {
        println!("   Popped: {}", val);
    }
    
    println!("\n4. After all pops:");
    println!("   Is empty? {}", list.is_empty());
    
    println!("\n💡 Linked List vs Array:");
    println!("   Insertion at front: O(1) vs O(n)");
    println!("   Access by index: O(n) vs O(1)");
    println!("   Memory: Non-contiguous vs Contiguous");
    
    println!("\n✅ Use linked lists when frequent insertions/deletions at front!");
}
