// Chapter 7 Practice Exercises

#[cfg(test)]
mod exercises {
    // Exercise 1: Module visibility
    #[test]
    fn exercise_01_public_module() {
        // TODO: Create a module 'garden' with a public function 'plant'
        // mod garden {
        //     ...
        // }
        
        // garden::plant();
    }
    
    // Exercise 2: Nested modules
    #[test]
    fn exercise_02_nested() {
        // TODO: Create nested modules: restaurant::kitchen::tools
        // with a public function 'get_knife'
    }
    
    // Exercise 3: Using super
    #[test]
    fn exercise_03_super() {
        // TODO: Create a parent function and have child use super:: to call it
    }
    
    // Exercise 4: use keyword
    #[test]
    fn exercise_04_use() {
        // TODO: Bring std::collections::HashMap into scope with use
        // Create a HashMap
    }
    
    // Exercise 5: pub use re-export
    #[test]
    fn exercise_05_reexport() {
        // TODO: Create a module with re-exported items using pub use
    }
}
