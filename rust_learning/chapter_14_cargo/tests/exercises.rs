// Chapter 14 Exercises - Cargo Practice

#[cfg(test)]
mod exercises {
    // Exercise 1: Profile configuration
    // TODO: In Cargo.toml, set release opt-level to 3
    // Verify size difference between dev and release builds
    
    // Exercise 2: Workspace creation  
    // TODO: Create a workspace with two crates:
    // - calculator (library)
    // - calc_cli (binary using calculator)
    
    // Exercise 3: Documentation
    #[test]
    fn exercise_03_documentation() {
        // TODO: Write documentation for this function:
        /// Your docs here
        fn add(a: i32, b: i32) -> i32 {
            a + b
        }
        
        // Run: cargo doc --open
    }
    
    // Exercise 4: Custom command
    // TODO: Install cargo-tree
    // Run: cargo tree to see dependency tree
    
    // Exercise 5:Benchmarking
    // TODO: Compare performance of debug vs release build
    // Create a simple loop and time it
}
