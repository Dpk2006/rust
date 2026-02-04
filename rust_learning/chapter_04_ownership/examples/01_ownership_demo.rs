fn main() {
    println!("=== Ownership Demo ===\n");
    
    // Example 1: Move semantics
    println!("Example 1: Move");
    let s1 = String::from("hello");
    let s2 = s1;  // s1 moved to s2
    // println!("{}", s1);  // Would error!
    println!("s2 = {}", s2);
    
    // Example 2: Clone
    println!("\nExample 2: Clone");
    let s3 = String::from("world");
    let s4 = s3.clone();
    println!("s3 = {}, s4 = {}", s3, s4);
    
    // Example 3: Copy types
    println!("\nExample 3: Copy (integers)");
    let x = 5;
    let y = x;
    println!("x = {}, y = {}", x, y);
    
    // Example 4: References
    println!("\nExample 4: References");
    let s5 = String::from("hello");
    let len = calculate_length(&s5);
    println!("Length of '{}' is {}", s5, len);
    
    // Example 5: Mutable references
    println!("\nExample 5: Mutable references");
    let mut s6 = String::from("hello");
    change(&mut s6);
    println!("{}", s6);
    
    // Example 6: Slices
    println!("\nExample 6: Slices");
    let s7 = String::from("hello world");
    let word = first_word(&s7);
    println!("First word: {}", word);
    
    println!("\n✅ Complete!");
}

fn calculate_length(s: &String) -> usize {
    s.len()
}

fn change(s: &mut String) {
    s.push_str(", world");
}

fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    
    &s[..]
}
