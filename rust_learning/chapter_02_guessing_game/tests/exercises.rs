// Chapter 2 Practice Exercises
// YOUR TASK: Build a guessing game step by step!

// TODO: Import necessary modules
// use std::io;
// use std::cmp::Ordering;
// use rand::Rng;

#[cfg(test)]
mod exercises {
    // Exercise 1: Generate a random number
    #[test]
    fn exercise_01_random_number() {
        // TODO: Generate a random number between 1 and 100
        // Hint: use rand::thread_rng().gen_range(1..=100)
        
        // let secret = ...;
        // assert!(secret >= 1 && secret <= 100);
    }
    
    // Exercise 2: Read user input
    #[test]
    fn exercise_02_read_input() {
        // TODO: Create a function that reads a line of input
        // and returns it as a String
        
        // This is a placeholder - implement the function
    }
    
    // Exercise 3: Parse string to number
    #[test]
    fn exercise_03_parse_number() {
        // TODO: Parse "42" string to u32
        // Handle error case properly
        
        // let input = "42";
        // let num: u32 = match input.parse() {
        //     Ok(n) => n,
        //     Err(_) => panic!("Failed to parse"),
        // };
        // assert_eq!(num, 42);
    }
    
    // Exercise 4: Compare two numbers
    #[test]
    fn exercise_04_compare() {
        // TODO: Compare 50 and 100 using .cmp()
        // Print appropriate message
        
        // use std::cmp::Ordering;
        // match 50.cmp(&100) {
        //     Ordering::Less => // ...,
        //     Ordering::Greater => // ...,
        //     Ordering::Equal => // ...,
        // }
    }
    
    // Exercise 5: Input validation
    #[test]
    fn exercise_05_validate() {
        // TODO: Write a function that validates
        // a number is between 1 and 100
        
        // fn is_valid(num: u32) -> bool {
        //     // your code here
        // }
        
        // assert!(is_valid(50));
        // assert!(!is_valid(0));
        // assert!(!is_valid(101));
    }
}

// CHALLENGE: Build the complete guessing game!
// Use all the concepts from the exercises above
// Reference: lessons/07_final_game.md
