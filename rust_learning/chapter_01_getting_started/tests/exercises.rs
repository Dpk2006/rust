// Chapter 1 Practice Exercises
// Run with: cargo test
// 
// YOUR TASK: Make all these tests pass!
// Don't look at the solutions until you've tried!

#[cfg(test)]
mod exercises {
    
    // Exercise 1: Fix the Hello World
    // The code below won't compile. Fix it!
    #[test]
    fn exercise_01_hello_world() {
        // TODO: This is a function call, not a macro. Fix it!
        // println("Hello, Rust!");
        
        // Write your solution here:
        
    }
    
    // Exercise 2: Print with variables
    #[test]
    fn exercise_02_print_variable() {
        let language = "Rust";
        let year = 2015;
        
        // TODO: Print "Rust was released in 2015" using the variables
        // Replace this line with your println! statement
        
        // Expected output: "Rust was released in 2015"
    }
    
    // Exercise 3: Create and print a variable
    #[test]
    fn exercise_03_create_variable() {
        // TODO: Create a variable called 'x' with value 42
        // Then print it
        
        // Uncomment and complete:
        // let x = ___;
        // println!("x = {}", ___);
    }
    
    // Exercise 4: Debug printing
    #[test]
    fn exercise_04_debug_print() {
        let tuple = (1, "hello", true);
        
        // TODO: Print this tuple using debug formatting
        // Hint: Normal {} won't work for tuples
        
    }
    
    // Exercise 5: Multiple variables
    #[test]
    fn exercise_05_multiple_vars() {
        let name = "Alice";
        let age = 30;
        let city = "New York";
        
        // TODO: Print "Alice is 30 years old and lives in New York"
        // Use a single println! with all three variables
        
    }
    
    // Exercise 6: Number formatting
    #[test]
    fn exercise_06_format_number() {
        let pi = 3.14159265359;
        
        // TODO: Print pi with exactly 2 decimal places
        // Expected output: "Pi: 3.14"
        // Hint: Use {:.2}
        
    }
    
    // Exercise 7: Your turn!
    #[test]
    fn exercise_07_personal_info() {
        // TODO: Create variables for:
        // - your name (or any name)
        // - your age
        // - your favorite programming language
        // Then print: "My name is X, I'm Y years old, and I love Z!"
        
    }
}

// Solutions are in: lessons/solutions.md
// Try to solve them yourself first!
