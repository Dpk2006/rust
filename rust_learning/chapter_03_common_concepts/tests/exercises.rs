// Chapter 3 Practice Exercises

#[cfg(test)]
mod exercises {
    // Exercise 1: Variables and mutability
    #[test]
    fn exercise_01_mutability() {
        // TODO: Fix this code to make it compile
        // let x = 5;
        // x = 6;
        // assert_eq!(x, 6);
    }
    
    // Exercise 2: Shadowing
    #[test]
    fn exercise_02_shadowing() {
        // TODO: Use shadowing to change x from 5 to 10
        // let x = 5;
        // ... your code here
        // assert_eq!(x, 10);
    }
    
    // Exercise 3: Functions
    #[test]
    fn exercise_03_functions() {
        // TODO: Implement this function
        // fn add_five(x: i32) -> i32 {
        //     // your code here
        // }
        // assert_eq!(add_five(3), 8);
    }
    
    // Exercise 4: Control flow
    #[test]
    fn exercise_04_control_flow() {
        // TODO: Implement a function that returns "even" or "odd"
        // fn even_or_odd(n: i32) -> &'static str {
        //     // your code here
        // }
        // assert_eq!(even_or_odd(4), "even");
        // assert_eq!(even_or_odd(7), "odd");
    }
    
    // Exercise 5: Loops
    #[test]
    fn exercise_05_loops() {
        // TODO: Use a loop to sum numbers 1 to 10
        // let mut sum = 0;
        // ... your loop here
        // assert_eq!(sum, 55);
    }
    
    // Exercise 6: For loop
    #[test]
    fn exercise_06_for_loop() {
        // TODO: Use a for loop to count even numbers in array
        // let numbers = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
        // let mut count = 0;
        // ... your code here
        // assert_eq!(count, 5);
    }
    
    // Exercise 7: DSA - Array reversal
    #[test]
    fn exercise_07_reverse_array() {
        // TODO: Implement array reversal
        // fn reverse(arr: &mut [i32]) {
        //     // your code here
        // }
        // let mut arr = [1, 2, 3, 4, 5];
        // reverse(&mut arr);
        // assert_eq!(arr, [5, 4, 3, 2, 1]);
    }
    
    // Exercise 8: DSA - Find maximum
    #[test]
    fn exercise_08_find_max() {
        // TODO: Find maximum element
        // fn find_max(arr: &[i32]) -> Option<i32> {
        //     // your code here
        // }
        // assert_eq!(find_max(&[1, 5, 3, 9, 2]), Some(9));
        // assert_eq!(find_max(&[]), None);
    }
}
