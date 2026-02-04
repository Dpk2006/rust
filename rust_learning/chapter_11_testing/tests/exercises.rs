// Chapter 11 Testing Exercises

pub fn multiply(a: i32, b: i32) -> i32 {
    a * b
}

#[cfg(test)]
mod exercises {
    use super::*;

    // Exercise 1: Basic test
    #[test]
    fn exercise_01_basic_assert() {
        // TODO: Test that multiply(2, 3) equals 6
        // assert_eq!(multiply(2, 3), 6);
    }

    // Exercise 2: Multiple assertions
    #[test]
    fn exercise_02_multiple() {
        // TODO: Test that 10 > 5 and 10 < 20
        // assert!(10 > 5);
        // assert!(10 < 20);
    }

    // Exercise 3: Custom message
    #[test]
    fn exercise_03_custom_message() {
        // TODO: Add custom message to assertion
        // assert_eq!(2 + 2, 4, "Math is broken!");
    }

    // Exercise 4: should_panic
    #[test]
    #[should_panic]
    fn exercise_04_panic() {
        // TODO: Call panic!() to make this test pass
        // panic!("Expected panic");
    }

    // Exercise 5: Result in tests
    #[test]
    fn exercise_05_result() -> Result<(), String> {
        // TODO: Return Ok(()) if test passes, Err otherwise
        // if 5 > 3 {
        //     Ok(())
        // } else {
        //     Err(String::from("5 is not greater than 3"))
        // }
        Ok(())
    }
}
