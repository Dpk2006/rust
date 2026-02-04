use std::io;

fn main() {
    println!("=== User Input Demo ===\n");
    
    // Example 1: Basic input
    println!("Example 1: Basic Input");
    println!("What's your name?");
    let mut name = String::new();
    io::stdin()
        .read_line(&mut name)
        .expect("Failed to read name");
    println!("Hello, {}!", name.trim());
    
    // Example 2: Number input
    println!("\nExample 2: Number Input");
    println!("Enter your age:");
    let mut age_str = String::new();
    io::stdin()
        .read_line(&mut age_str)
        .expect("Failed to read age");
    
    let age: u32 = age_str.trim()
        .parse()
        .expect("Please enter a valid number!");
    
    println!("You are {} years old", age);
    println!("In 10 years, you'll be {}", age + 10);
    
    // Example 3: Simple calculator
    println!("\nExample 3: Simple Calculator");
    println!("Enter first number:");
    let mut num1 = String::new();
    io::stdin().read_line(&mut num1).expect("Failed");
    let num1: f64 = num1.trim().parse().expect("Invalid number");
    
    println!("Enter second number:");
    let mut num2 = String::new();
    io::stdin().read_line(&mut num2).expect("Failed");
    let num2: f64 = num2.trim().parse().expect("Invalid number");
    
    println!("\nResults:");
    println!("{} + {} = {}", num1, num2, num1 + num2);
    println!("{} - {} = {}", num1, num2, num1 - num2);
    println!("{} * {} = {}", num1, num2, num1 * num2);
    println!("{} / {} = {:.2}", num1, num2, num1 / num2);
}
