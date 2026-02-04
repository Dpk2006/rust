// Chapter 16 Concurrency Exercises

use std::thread;
use std::sync::{mpsc, Arc, Mutex};

#[cfg(test)]
mod exercises {
    use super::*;

    // Exercise 1: Spawn thread
    #[test]
    fn exercise_01_spawn() {
        // TODO: Spawn a thread that prints 1-5
    }

    // Exercise 2: Channel communication
    #[test]
    fn exercise_02_channel() {
        // TODO: Send vector of numbers through channel
        // Calculate sum in receiving thread
    }

    // Exercise 3: Shared counter
    #[test]
    fn exercise_03_shared_state() {
        // TODO: Create Arc<Mutex<i32>> counter
        // Spawn 10 threads that increment it
        // Assert final value is 10
    }

    // Exercise 4: Multiple producers
    #[test]
    fn exercise_04_multiple_producers() {
        // TODO: Clone tx, spawn multiple threads
        // Each sends messages through channel
    }

    // Exercise 5: Parallel sum
    #[test]
    fn exercise_05_parallel_sum() {
        // TODO: Split vector into chunks
        // Calculate sum of each chunk in parallel
        // Combine results
    }
}
