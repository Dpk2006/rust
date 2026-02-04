// Chapter 13 Functional Programming Exercises

#[cfg(test)]
mod exercises {
    // Exercise 1: Closure basics
    #[test]
    fn exercise_01_closure() {
        // TODO: Create a closure that squares a number
        // let square = |x| ...;
        // assert_eq!(square(4), 16);
    }

    // Exercise 2: Capturing environment
    #[test]
    fn exercise_02_capture() {
        let multiplier = 3;
        // TODO: Create closure that multiplies by 'multiplier'
        // let multiply_by_three = |x| ...;
        // assert_eq!(multiply_by_three(5), 15);
    }

    // Exercise 3: Iterator map
    #[test]
    fn exercise_03_map() {
        let numbers = vec![1, 2, 3, 4, 5];
        // TODO: Use map to double all numbers
        // let doubled: Vec<_> = numbers.iter()...;
        // assert_eq!(doubled, vec![2, 4, 6, 8, 10]);
    }

    // Exercise 4: Iterator filter
    #[test]
    fn exercise_04_filter() {
        let  numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
        // TODO: Filter to keep only numbers > 5
        // let filtered: Vec<_> = numbers.into_iter()...;
        // assert_eq!(filtered, vec![6, 7, 8, 9, 10]);
    }

    // Exercise 5: Chaining
    #[test]
    fn exercise_05_chain() {
        let numbers = vec![1, 2, 3, 4, 5, 6];
        // TODO: Filter evens, square them, sum
        // let result: i32 = numbers.iter()...;
        // assert_eq!(result, 56);  // 2² + 4² + 6² = 4 + 16 + 36
    }

    // Exercise 6: Custom iterator
    #[test]
    fn exercise_06_custom() {
        // TODO: Create Fibonacci iterator
        // struct Fib { curr: u32, next: u32 }
        // impl Iterator for Fib { ... }
        // Take first 5 fibonacci numbers: 1, 1, 2, 3, 5
    }
}
