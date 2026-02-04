fn main() {
    println!("=== Functions Demo ===\n");
    
    // Example 1: Basic function calls
    println!("Example 1: Basic functions");
    greet("Alice");
    greet("Bob");
    
    // Example 2: Functions with return values
    println!("\nExample 2: Return values");
    let sum = add(5, 3);
    println!("5 + 3 = {}", sum);
    
    let product = multiply(4, 7);
    println!("4 * 7 = {}", product);
    
    // Example 3: Multiple parameters
    println!("\nExample 3: Multiple parameters");
    print_sum(10, 20);
    print_sum(100, 200);
    
    // Example 4: Expression blocks
    println!("\nExample 4: Expression blocks");
    let result = {
        let x = 3;
        x + 1  // Return value (no semicolon)
    };
    println!("Result: {}", result);
    
    // Example 5: if as expression
    println!("\nExample 5: if as expression");
    let number = if true { 5 } else { 6 };
    println!("Number: {}", number);
    
    println!("\n✅ Complete!");
}

fn greet(name: &str) {
    println!("Hello, {}!", name);
}

fn add(a: i32, b: i32) -> i32 {
    a + b  // Implicit return
}

fn multiply(a: i32, b: i32) -> i32 {
    return a * b;  // Explicit return
}

fn print_sum(a: i32, b: i32) {
    println!("{} + {} = {}", a, b, a + b);
}
