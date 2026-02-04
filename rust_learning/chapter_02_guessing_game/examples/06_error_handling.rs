use std::io;

fn main() {
    println!("=== Error Handling ===\n");
    
    // Example 1: Handling parse errors
    println!("Example 1: Parse with error handling");
    let inputs = ["42", "abc", "100"];
    
    for input in inputs {
        match input.parse::<i32>() {
            Ok(num) => println!("'{}' -> {}", input, num),
            Err(_) => println!("'{}' -> Invalid number!", input),
        }
    }
    
    // Example 2: Input validation loop
    println!("\nExample 2: Input validation");
    println!("Enter a number between 1-10:");
    
    let number = loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read");
        
        let num: i32 = match input.trim().parse() {
            Ok(n) => n,
            Err(_) => {
                println!("Invalid! Enter a number:");
                continue;
            }
        };
        
        if num < 1 || num > 10 {
            println!("Out of range! Enter 1-10:");
            continue;
        }
        
        break num;
    };
    
    println!("You entered: {}", number);
    
    // Example 3: Multiple validation
    println!("\nExample 3: Age validation");
    println!("Enter your age:");
    
    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed");
        
        let age: u8 = match input.trim().parse() {
            Ok(num) if num > 0 && num < 150 => num,
            Ok(_) => {
                println!("Invalid age! Try again:");
                continue;
            }
            Err(_) => {
                println!("Please enter a number:");
                continue;
            }
        };
        
        println!("Age: {}", age);
        break;
    }
    
    println!("\n✅ Complete!");
}
