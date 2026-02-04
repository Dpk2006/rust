// Error Handling Example

use std::fs::File;
use std::io::{self, Read};

fn main() {
    println!("=== Error Handling Demo ===\n");

    // Example 1: panic! (comment out to see others)
    // panic!("This is a panic!");

    // Example 2: Using Result with match
    println!("1. Opening file with match:");
    let f = File::open("hello.txt");
    let f = match f {
        Ok(file) => file,
        Err(error) => {
            println!("   Failed to open file: {}", error);
            return;
        }
    };
    println!("   File opened successfully!\n");

    // Example 3: Using ? operator
    println!("2. Using ? operator:");
    match read_file_with_question_mark() {
        Ok(contents) => println!("   File contents: {}", contents),
        Err(e) => println!("   Error: {}", e),
    }
    println!();

    // Example 4: Custom error type
    println!("3. Custom error:");
    match divide(10, 0) {
        Ok(result) => println!("   Result: {}", result),
        Err(e) => println!("   {}", e),
    }
}

fn read_file_with_question_mark() -> Result<String, io::Error> {
    let mut s = String::new();
    File::open("example.txt")?.read_to_string(&mut s)?;
    Ok(s)
}

#[derive(Debug)]
struct DivisionError {
    message: String,
}

impl std::fmt::Display for DivisionError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Division error: {}", self.message)
    }
}

impl std::error::Error for DivisionError {}

fn divide(a: i32, b: i32) -> Result<i32, DivisionError> {
    if b == 0 {
        Err(DivisionError {
            message: String::from("Cannot divide by zero!"),
        })
    } else {
        Ok(a / b)
    }
}
