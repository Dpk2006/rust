/// Greets someone by name
fn greet(name: &str) {
    println!("Hello, {}!", name);
}

/**
 * Says goodbye to someone
 * 
 * # Arguments
 * * `name` - The person to say goodbye to
 */
fn farewell(name: &str) {
    println!("Goodbye, {}!", name);
}

fn main() {
    println!("=== Comments in Rust ===\n");
    
    greet("Alice");
    farewell("Bob");
    
    let x = 5;
    
    println!("\nx = {}", x);
    
    // TODO: Add more examples
    // NOTE: Check cargo doc output
    
    println!("\n✅ Complete!");
    println!("💡 Run 'cargo doc --open' to see documentation!");
}
