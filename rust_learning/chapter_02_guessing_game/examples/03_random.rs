use rand::Rng;

fn main() {
    println!("=== Random Number Generation ===\n");
    
    // Example 1: Basic random number in range
    println!("Example 1: Random number 1-100");
    let num = rand::thread_rng().gen_range(1..=100);
    println!("Random number: {}", num);
    
    // Example 2: Multiple random numbers
    println!("\nExample 2: Roll 5 dice");
    for i in 1..=5 {
        let roll = rand::thread_rng().gen_range(1..=6);
        println!("Roll {}: {}", i, roll);
    }
    
    // Example 3: Random float
    println!("\nExample 3: Random float 0.0-1.0");
    let float: f64 = rand::thread_rng().gen();
    println!("Random float: {:.4}", float);
    
    // Example 4: Random boolean
    println!("\nExample 4: Coin flip");
    for i in 1..=5 {
        let heads: bool = rand::random();
        println!("Flip {}: {}", i, if heads { "Heads" } else { "Tails" });
    }
    
    // Example 5: Random choice
    println!("\nExample 5: Random choice");
    let choices = ["Rock", "Paper", "Scissors"];
    let index = rand::thread_rng().gen_range(0..choices.len());
    println!("Computer chose: {}", choices[index]);
    
    // Example 6: Random character
    println!("\nExample 6: Random lowercase letter");
    let ch = rand::thread_rng().gen_range(b'a'..=b'z') as char;
    println!("Random letter: {}", ch);
    
    println!("\n✅ Complete!");
}
