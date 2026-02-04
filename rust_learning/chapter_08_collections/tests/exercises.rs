// Chapter 8 Collection Exercises

use std::collections::HashMap;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exercise_01_median() {
        // TODO: Implement function to find median of a vector
        fn median(numbers: &[i32]) -> f64 {
            // Sort, then return middle value
            todo!()
        }
        
        // assert_eq!(median(&vec![1, 2, 3, 4, 5]), 3.0);
    }

    #[test]
    fn exercise_02_mode() {
        // TODO: Find the mode (most common value)
        fn mode(numbers: &[i32]) -> i32 {
            // Use HashMap to count occurrences
            todo!()
        }
        
        // assert_eq!(mode(&vec![1, 2, 2, 3, 3, 3]), 3);
    }

    #[test]
    fn exercise_03_pig_latin() {
        // TODO: Convert string to Pig Latin
        // "first" -> "irst-fay"
        // "apple" -> "apple-hay"
        fn pig_latin(word: &str) -> String {
            todo!()
        }
        
        // assert_eq!(pig_latin("first"), "irst-fay");
    }

    #[test]
    fn exercise_04_department_employees() {
        // TODO: Create a HashMap to store employees by department
        // Add interface: "Add Sally to Engineering"
        // List interface: "List Engineering"
        
        let mut company: HashMap<String, Vec<String>> = HashMap::new();
        
        // Add your solution here
    }
}
