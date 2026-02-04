fn main() {
    println!("=== Control Flow Demo ===\n");
    
    // Example 1: Basic if/else
    println!("Example 1: if/else");
    let number = 7;
    if number < 5 {
        println!("{} is less than 5", number);
    } else {
        println!("{} is >= 5", number);
    }
    
    // Example 2: else if
    println!("\nExample 2: else if chain");
    let score = 85;
    if score >= 90 {
        println!("Grade: A");
    } else if score >= 80 {
        println!("Grade: B");
    } else if score >= 70 {
        println!("Grade: C");
    } else {
        println!("Grade: F");
    }
    
    // Example 3: if as expression
    println!("\nExample 3: if as expression");
    let condition = true;
    let value = if condition { 100 } else { 200 };
    println!("Value: {}", value);
    
    // Example 4: Nested if
    println!("\nExample 4: Nested if");
    let x = 5;
    let y = 10;
    if x < 10 {
        if y > 5 {
            println!("x < 10 and y > 5");
        }
    }
    
    println!("\n✅ Complete!");
}
