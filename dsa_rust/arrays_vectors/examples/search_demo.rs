// Binary Search Example
use dsa_rust::{binary_search, linear_search, find_max, reverse};

fn main() {
    println!("=== Array Algorithms Demo ===\n");
    
    // Linear Search
    println!("1. Linear Search:");
    let arr = [1, 3, 5, 7, 9, 11, 13];
    match linear_search(&arr, &7) {
        Some(index) => println!("   Found 7 at index {}", index),
        None => println!("   Not found"),
    }
    
    // Binary Search
    println!("\n2. Binary Search:");
    match binary_search(&arr, &7) {
        Some(index) => println!("   Found 7 at index {} (sorted array)", index),
        None => println!("   Not found"),
    }
    
    // Find Maximum
    println!("\n3. Find Maximum:");
    let numbers = [34, 12, 89, 23, 56, 7];
    if let Some(max) = find_max(&numbers) {
        println!("   Maximum in {:?} is {}", numbers, max);
    }
    
    // Reverse Array
    println!("\n4. Reverse Array:");
    let mut rev_arr = [1, 2, 3, 4, 5];
    println!("   Before: {:?}", rev_arr);
    reverse(&mut rev_arr);
    println!("   After:  {:?}", rev_arr);
    
    // Performance comparison
    println!("\n5. Performance Comparison:");
    let large_arr: Vec<i32> = (1..=1000).collect();
    
    println!("   Array size: 1000 elements");
    println!("   Linear search worst case: O(n) = 1000 comparisons");
    println!("   Binary search worst case: O(log n) ≈ 10 comparisons");
    
    println!("\n✅ All algorithms demonstrated!");
}
