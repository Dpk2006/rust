use std::io;
use std::cmp::Ordering;
use rand::Rng;

fn main() {
    println!("🎮 Guess the Number Game!");
    println!("I'm thinking of a number between 1 and 100.\n");
    
    let secret_number = rand::thread_rng().gen_range(1..=100);
    let mut attempts = 0;
    
    loop {
        println!("Please input your guess:");
        
        let mut guess = String::new();
        
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");
        
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("❌ Please enter a valid number!\n");
                continue;
            }
        };
        
        if guess < 1 || guess > 100 {
            println!("❌ Please guess between 1 and 100!\n");
            continue;
        }
        
        attempts += 1;
        println!("You guessed: {}", guess);
        
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("📉 Too small!\n"),
            Ordering::Greater => println!("📈 Too big!\n"),
            Ordering::Equal => {
                println!("\n🎉 You win!");
                println!("🏆 It took you {} attempts!", attempts);
                break;
            }
        }
    }
}
