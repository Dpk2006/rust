// Chapter 17 OOP Exercises

#[cfg(test)]
mod exercises {
    // Exercise 1: Encapsulation
    #[test]
    fn exercise_01_encapsulation() {
        // TODO: Create a struct with private fields
        // Provide public methods to interact with data
        // struct BankAccount { balance: f64 }
        // impl BankAccount {
        //     pub fn deposit(&mut self, amount: f64) { ... }
        //     pub fn balance(&self) -> f64 { ... }
        // }
    }

    // Exercise 2: Trait objects
    #[test]
    fn exercise_02_trait_objects() {
        // TODO: Create Animal trait with speak() method
        // Implement for Dog and Cat
        // Store different animals in Vec<Box<dyn Animal>>
    }

    // Exercise 3: State pattern
    #[test]
    fn exercise_03_state_pattern() {
        // TODO: Implement traffic light state machine
        // States: Red, Yellow, Green
        // Methods: next() to transition
    }
}
