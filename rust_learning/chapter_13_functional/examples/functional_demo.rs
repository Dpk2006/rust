// Functional Programming Demo

fn main() {
    println!("=== Closures Demo ===\n");

    // 1. Basic closure
    let add_one = |x| x + 1;
    println!("5 + 1 = {}", add_one(5));

    // 2. Capturing environment
    let factor = 3;
    let multiply = |x| x * factor;
    println!("4 * {} = {}", factor, multiply(4));

    // 3. Move closure
    let list = vec![1, 2, 3];
    let consumes = move || println!("List: {:?}", list);
    consumes();

    println!("\n=== Iterators Demo ===\n");

    // 4. Iterator adaptors
    let numbers = vec![1, 2, 3, 4, 5, 6];
    let sum: i32 = numbers
        .iter()
        .filter(|&x| x % 2 == 0)  //  Keep even
        .map(|x| x * x)           // Square
        .sum();                   // Sum
    
    println!("Sum of squares of evens: {}", sum);

    // 5. Complex chain
    let words = vec!["hello", "world", "rust", "programming"];
    let long_words: Vec<_> = words
        .iter()
        .filter(|word| word.len() > 4)
        .map(|word| word.to_uppercase())
        .collect();
    
    println!("Long words (uppercase): {:?}", long_words);

    // 6. Custom iterator
    for num in Counter::new() {
        println!("Counter: {}", num);
    }
}

// Custom Iterator
struct Counter {
    count: u32,
}

impl Counter {
    fn new() -> Counter {
        Counter { count: 0 }
    }
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.count < 5 {
            self.count += 1;
            Some(self.count)
        } else {
            None
        }
    }
}
