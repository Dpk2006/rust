// Binary Search Tree Demo
use trees::BST;

fn main() {
    println!("=== Binary Search Tree Demo ===\n");
    
    let mut bst = BST::new();
    
    println!("Inserting: 50, 30, 70, 20, 40, 60, 80");
    bst.insert(50);
    bst.insert(30);
    bst.insert(70);
    bst.insert(20);
    bst.insert(40);
    bst.insert(60);
    bst.insert(80);
    
    println!("\nTree structure:");
    println!("       50");
    println!("      /  \\");
    println!("    30    70");
    println!("   /  \\  /  \\");
    println!("  20  40 60  80");
    
    println!("\n📍 Searching:");
    let searches = [50, 40, 60, 100];
    for &val in &searches {
        let found = bst.search(&val);
        println!("   Search {}: {}", val, if found { "✅ Found" } else { "❌ Not found" });
    }
    
    println!("\n💡 BST Operations:");
    println!("   Insert: O(log n) average, O(n) worst");
    println!("   Search: O(log n) average, O(n) worst");
    println!("   Delete: O(log n) average, O(n) worst");
    
    println!("\n✅ BST is great for ordered data!");
}
