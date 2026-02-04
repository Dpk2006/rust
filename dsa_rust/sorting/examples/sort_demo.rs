// Sorting Algorithms Demo
use sorting::{bubble_sort, selection_sort, merge_sort};

fn main() {
    println!("=== Sorting Algorithms Demo ===\n");
    
    let original = [64, 34, 25, 12, 22, 11, 90];
    
    // Bubble Sort
    println!("1. Bubble Sort (O(n²)):");
    let mut arr = original.clone();
    println!("   Before: {:?}", arr);
    bubble_sort(&mut arr);
    println!("   After:  {:?}", arr);
    
    // Selection Sort
    println!("\n2. Selection Sort (O(n²)):");
    let mut arr = original.clone();
    println!("   Before: {:?}", arr);
    selection_sort(&mut arr);
    println!("   After:  {:?}", arr);
    
    // Merge Sort
    println!("\n3. Merge Sort (O(n log n)):");
    let mut arr = original.clone();
    println!("   Before: {:?}", arr);
    merge_sort(&mut arr);
    println!("   After:  {:?}", arr);
    
    // Performance comparison
    println!("\n📊 Performance Comparison:");
    println!("   Array size: n = 7");
    println!("   Bubble Sort:    ~49 comparisons (n²)");
    println!("   Selection Sort: ~49 comparisons (n²)");
    println!("   Merge Sort:     ~17 comparisons (n log n)");
    
    println!("\n   For n = 1000:");
    println!("   Bubble/Selection: ~1,000,000 comparisons");
    println!("   Merge Sort:       ~10,000 comparisons");
    
    println!("\n✅ Merge Sort is much faster for large datasets!");
}
