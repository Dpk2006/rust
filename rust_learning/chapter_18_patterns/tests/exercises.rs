// Chapter 18 Pattern Exercises

#[cfg(test)]
mod exercises {
    // Exercise 1: Destructuring
    #[test]
    fn exercise_01_destructuring() {
        let tuple = (1, 2, 3);
        // TODO: Destructure into three variables
        // let (a, b, c) = tuple;
        // assert_eq!(a, 1);
    }

    // Exercise 2: Match with ranges
    #[test]
    fn exercise_02_ranges() {
        // TODO: Write a function that categorizes age
        // fn categorize_age(age: u32) -> &'static str {
        //     match age {
        //         0..=12 => "child",
        //         13..=19 => "teen",
        //         20..=64 => "adult",
        //         _ => "senior",
        //     }
        // }
    }

    // Exercise 3: Match guards
    #[test]
    fn exercise_03_guards() {
        // TODO: Match number, but with condition
        // let num = 6;
        // match num {
        //     x if x % 2 == 0 => println!("even"),
        //     _ => println!("odd"),
        // }
    }
}
