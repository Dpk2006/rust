// Chapter 4 Practice Exercises

#[cfg(test)]
mod exercises {
    // Exercise 1: Ownership basics
    #[test]
    fn exercise_01_ownership() {
        // TODO: Fix the ownership issue
        // let s1 = String::from("hello");
        // let s2 = s1;
        // println!("{}, world!", s1);  // Error!
    }
    
    // Exercise 2: Clone
    #[test]
    fn exercise_02_clone() {
        // TODO: Use clone to keep both variables valid
        // let s1 = String::from("hello");
        // ...your code here
        // println!("s1 = {}, s2 = {}", s1, s2);
    }
    
    // Exercise 3: References
    #[test]
    fn exercise_03_references() {
        // TODO: Implement calculate_length using references
        // fn calculate_length(s: &String) -> usize {
        //     // your code here
        // }
        // let s = String::from("hello");
        // let len = calculate_length(&s);
        // assert_eq!(len, 5);
        // println!("String still valid: {}", s);
    }
    
    // Exercise 4: Mutable references
    #[test]
    fn exercise_04_mutable_references() {
        // TODO: Implement change to modify string
        // fn change(s: &mut String) {
        //     // your code here
        // }
        // let mut s = String::from("hello");
        // change(&mut s);
        // assert_eq!(s, "hello, world");
    }
    
    // Exercise 5: Slices
    #[test]
    fn exercise_05_slices() {
        // TODO: Implement first_word using slices
        // fn first_word(s: &str) -> &str {
        //     // your code here
        // }
        // assert_eq!(first_word("hello world"), "hello");
        // assert_eq!(first_word("hello"), "hello");
    }
    
    // Exercise 6: Multiple references
    #[test]
    fn exercise_06_multiple_refs() {
        // TODO: Fix the borrowing issue
        // let mut s = String::from("hello");
        // let r1 = &s;
        // let r2 = &s;
        // let r3 = &mut s;  // Error!
        // println!("{}, {}, {}", r1, r2, r3);
    }
    
    // Exercise 7: String vs &str
    #[test]
    fn exercise_07_string_types() {
        // TODO: Implement a function that works with both
        // fn print_string(s: &str) {
        //     println!("{}", s);
        // }
        // let string = String::from("hello");
        // let str_slice = "world";
        // print_string(&string);
        // print_string(str_slice);
    }
}
