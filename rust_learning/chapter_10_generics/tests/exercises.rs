// Chapter 10 Generic Types Exercises

#[cfg(test)]
mod exercises {
    // Exercise 1: Generic function
    #[test]
    fn exercise_01_generic_function() {
        // TODO: Create a generic function to find the largest item
        // fn largest<T>(list: &[T]) -> T where T: PartialOrd + Copy {
        //     ...
        // }
        
        // let numbers = vec![34, 50, 25, 100, 65];
        // assert_eq!(largest(&numbers), 100);
    }

    // Exercise 2: Generic struct
    #[test]
    fn exercise_02_generic_struct() {
        // TODO: Create a Point<T> struct
        // struct Point<T> {
        //     x: T,
        //     y: T,
        // }
        
        // let integer_point = Point { x: 5, y: 10 };
        // let float_point = Point { x: 1.0, y: 4.0 };
    }

    // Exercise 3: Multiple generic types
    #[test]
    fn exercise_03_multiple_generics() {
        // TODO: Create Point<T, U> with different types for x and y
        // struct Point<T, U> { x: T, y: U }
        
        // let p = Point { x: 5, y: 4.0 };
    }

    // Exercise 4: Generic methods
    #[test]
    fn exercise_04_generic_methods() {
        // TODO: Implement method on Point<T>
        // impl<T> Point<T> {
        //     fn x(&self) -> &T { &self.x }
        // }
    }

    // Exercise 5: Trait bounds
    #[test]
    fn exercise_05_trait_bounds() {
        // TODO: Create a function that only works with Display types
        // fn print_it<T: std::fmt::Display>(item: T) {
        //     println!("{}", item);
        // }
    }
}
