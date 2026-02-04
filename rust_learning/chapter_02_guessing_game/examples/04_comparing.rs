use std::cmp::Ordering;

fn main() {
    println!("=== Comparing Values & Match ===\n");
    
    // Example 1: Basic comparison
    println!("Example 1: Comparing numbers");
    let a = 50;
    let b = 100;
    
    match a.cmp(&b) {
        Ordering::Less => println!("{} < {}", a, b),
        Ordering::Greater => println!("{} > {}", a, b),
        Ordering::Equal => println!("{} = {}", a, b),
    }
    
    // Example 2: Guessing game logic
    println!("\nExample 2: Guessing game logic");
    let secret = 42;
    let guesses = [25, 50, 42];
    
    for guess in guesses {
        print!("Guess {}: ", guess);
        match guess.cmp(&secret) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => println!("Correct!"),
        }
    }
    
    // Example 3: Match with patterns
    println!("\nExample 3: Match patterns");
    let numbers = [1, 4, 7, 15, 42];
    
    for num in numbers {
        let desc = match num {
            1 => "one",
            2 | 3 | 5 | 7 => "small prime",
            13..=19 => "teen",
            _ => "other",
        };
        println!("{} is {}", num, desc);
    }
    
    // Example 4: Match returns value
    println!("\nExample 4: Match as expression");
    let score = 85;
    let grade = match score {
        90..=100 => 'A',
        80..=89 => 'B',
        70..=79 => 'C',
        60..=69 => 'D',
        _ => 'F',
    };
    println!("Score {} = Grade {}", score, grade);
    
    // Example 5: Match with guards
    println!("\nExample 5: Match guards");
    let num = -5;
    match num {
        n if n < 0 => println!("{} is negative", n),
        n if n == 0 => println!("{} is zero", n),
        n if n % 2 == 0 => println!("{} is positive and even", n),
        n => println!("{} is positive and odd", n),
    }
    
    println!("\n✅ Complete!");
}
