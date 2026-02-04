# Lesson 7: Building the Complete Guessing Game

## 🎯 Objective
Integrate everything into the final guessing game!

---

## 🎮 Complete Game Code

```rust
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
```

---

## 🔍 Code Walkthrough

### 1. Imports
```rust
use std::io;
use std::cmp::Ordering;
use rand::Rng;
```
- `io` for user input
- `Ordering` for comparisons
- `Rng` trait for random numbers

### 2. Generate Secret Number
```rust
let secret_number = rand::thread_rng().gen_range(1..=100);
```
- Random number 1-100 inclusive
- Stored in immutable variable

### 3. Game Loop
```rust
loop {
    // ... game logic
}
```
- Infinite loop until correct guess
- Use `break` to exit

### 4. Input Handling
```rust
let mut guess = String::new();
io::stdin().read_line(&mut guess).expect("Failed to read line");
```
- Create mutable string
- Read user input

### 5. Parse with Error Handling
```rust
let guess: u32 = match guess.trim().parse() {
    Ok(num) => num,
    Err(_) => {
        println!("Please enter a valid number!");
        continue;
    }
};
```
- Try to parse as u32
- If invalid, show error and ask again

### 6. Validate Range
```rust
if guess < 1 || guess > 100 {
    println!("Please guess between 1 and 100!");
    continue;
}
```
- Check if guess is in valid range

### 7. Compare and Give Feedback
```rust
match guess.cmp(&secret_number) {
    Ordering::Less => println!("Too small!"),
    Ordering::Greater => println!("Too big!"),
    Ordering::Equal => {
        println!("You win!");
        break;
    }
}
```

---

## 🎨 Enhanced Features

### Add Difficulty Levels

```rust
println!("Choose difficulty:");
println!("1. Easy (1-50)");
println!("2. Medium (1-100)");
println!("3. Hard (1-200)");

let max = match get_input() {
    1 => 50,
    2 => 100,
    3 => 200,
    _ => 100,
};

let secret = rand::thread_rng().gen_range(1..=max);
```

### Add Hints

```rust
let difference = (guess as i32 - secret_number as i32).abs();

match difference {
    0 => println!("Perfect!"),
    1..=5 => println!("Very close!"),
    6..=15 => println!("Close!"),
    _ => {
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            _ => {}
        }
    }
}
```

### Limit Attempts

```rust
const MAX_ATTEMPTS: u32 = 7;
let mut attempts = 0;

loop {
    attempts += 1;
    
    if attempts > MAX_ATTEMPTS {
        println!("You lose! The number was {}", secret_number);
        break;
    }
    
    println!("Attempt {}/{}", attempts, MAX_ATTEMPTS);
    // ... rest of game logic
}
```

---

## 🏆 Running the Game

```bash
cargo run
```

Sample session:
```
🎮 Guess the Number Game!
I'm thinking of a number between 1 and 100.

Please input your guess:
50
You guessed: 50
📉 Too small!

Please input your guess:
75
You guessed: 75
📈 Too big!

Please input your guess:
62
You guessed: 62
📉 Too small!

Please input your guess:
68
You guessed: 68

🎉 You win!
🏆 It took you 4 attempts!
```

---

## ✅ What You Learned

Through building this game, you've mastered:

✅ **User Input** - `io::stdin().read_line()`  
✅ **Random Numbers** - `rand` crate  
✅ **Type Conversion** - `.parse()`  
✅ **Error Handling** - `match` with `Result`  
✅ **Comparisons** - `.cmp()` and `Ordering`  
✅ **Loops** - `loop`, `break`, `continue`  
✅ **Match Expressions** - Pattern matching  
✅ **Variables** - Mutable vs immutable  
✅ **External Crates** - Adding dependencies

---

## 🎯 Challenges

Try these enhancements:

1. **High Score** - Track best score (fewest attempts)
2. **Play Again** - Ask to play another round
3. **Statistics** - Show win rate, average attempts
4. **Time Limit** - Add a timer
5. **Two Players** - Players take turns guessing
6. **Hints System** - Give progressively better hints

---

## 💡 Next Steps

You've completed Chapter 2! 🎉

Move on to **Chapter 3: Common Programming Concepts** to learn:
- Functions in depth
- Control flow details
- More about data types
- Comments and documentation

---

**Congratulations!** You built a complete interactive Rust program! 🦀🚀
