// Chapter 9 Error Handling Exercises

#[cfg(test)]
mod exercises {
    use std::fs::File;
    use std::io::{self, Read};

    // Exercise 1: Handle with match
    #[test]
    fn exercise_01_match_result() {
        // TODO: Open a file, handle Ok and Err cases with match
        // If file doesn't exist, don't panic - just print message
    }

    // Exercise 2: Use ? operator
    #[test]
    fn exercise_02_question_mark() {
        // TODO: Create a function that returns Result<String, io::Error>
        // Use ? to propagate errors
        // fn read_file() -> Result<String, io::Error> {
        //     ...
        // }
    }

    // Exercise 3: Custom error type
    #[test]
    fn exercise_03_custom_error() {
        // TODO: Create a custom error type for age validation
        // struct AgeError { ... }
        // impl std::fmt::Display for AgeError { ... }
        // impl std::error::Error for AgeError {}
        //
        // fn validate_age(age: u8) -> Result<u8, AgeError> { ... }
    }

    // Exercise 4: Error conversion
    #[test]
    fn exercise_04_from_trait() {
        // TODO: Create MyError enum with Io and Parse variants
        // Implement From<io::Error> and From<ParseIntError>
        // This allows ? to work with different error types
    }

    // Exercise 5: Validation type
    #[test]
    fn exercise_05_validation() {
        // TODO: Create a Guess type that only allows 1-100
        // struct Guess { value: i32 }
        // impl Guess {
        //     pub fn new(value: i32) -> Result<Guess, String> { ... }
        //     pub fn value(&self) -> i32 { ... }
        // }
    }
}
