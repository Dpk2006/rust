# Lesson 6: Error Handling

## 🎯 Objective
Learn to handle errors gracefully in your programs.

---

## 🚨 Two Types of Errors

### Recoverable Errors
- Invalid input
- File not found
- Network timeout
- **Handle with `Result<T, E>`**

### Unrecoverable Errors
- Array index out of bounds
- Logic bugs
- **Handle with `panic!`**

---

## �� The `Result` Enum

```rust
enum Result<T, E> {
    Ok(T),      // Success, contains value of type T
    Err(E),     // Error, contains error of type E
}
```

---

## 🎯 Handling Results with Match

```rust
use std::io;

fn main() {
    let mut input = String::new();
    
    match io::stdin().read_line(&mut input) {
        Ok(bytes) => println!("Read {} bytes", bytes),
        Err(error) => println!("Error: {}", error),
    }
}
```

---

## ⚡ The `.expect()` Method

Quick way to handle errors (crashes on failure):

```rust
let guess: u32 = input.trim()
    .parse()
    .expect("Please enter a number!");
```

**What it does:**
- If `Ok(value)`, returns the value
- If `Err(e)`, crashes with your message

---

## 🔧 Graceful Error Handling

Instead of crashing, handle errors properly:

```rust
use std::io;

fn main() {
    loop {
        println!("Enter a number:");
        
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read");
        
        let guess: u32 = match input.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("That's not a number! Try again.");
                continue;
            }
        };
        
        println!("You entered: {}", guess);
        break;
    }
}
```

---

## 🎮 Guessing Game with Error Handling

```rust
use std::io;
use std::cmp::Ordering;
use rand::Rng;

fn main() {
    println!("Guess the number!");
    let secret = rand::thread_rng().gen_range(1..=100);
    
    loop {
        println!("Please input your guess:");
        
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");
        
        // Parse with error handling
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number!");
                continue;  // Ask again
            }
        };
        
        println!("You guessed: {}", guess);
        
        match guess.cmp(&secret) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
```

---

## 🎯 Validating Input Range

```rust
let guess: u32 = match guess.trim().parse() {
    Ok(num) if num >= 1 && num <= 100 => num,
    Ok(_) => {
        println!("Please enter a number between 1 and 100!");
        continue;
    }
    Err(_) => {
        println!("Please enter a valid number!");
        continue;
    }
};
```

---

## 💥 The `panic!` Macro

For unrecoverable errors:

```rust
fn divide(a: f64, b: f64) -> f64 {
    if b == 0.0 {
        panic!("Cannot divide by zero!");
    }
    a / b
}
```

**When to panic:**
- Programming errors (bugs)
- Impossible states
- Contract violations

**When NOT to panic:**
- User input errors ✅ Use `Result`
- External failures ✅ Use `Result`

---

## 🔄 The `?` Operator (Preview)

Quick error propagation:

```rust
fn read_number() -> Result<i32, std::num::ParseIntError> {
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;  // Propagate error
    let num = input.trim().parse()?;     // Propagate error
    Ok(num)
}
```

**What `?` does:**
- If `Ok(value)`, unwraps and continues
- If `Err(e)`, returns the error immediately

---

## ✅ Try It

Run the example:
```bash
cargo run --example 06_error_handling
```

---

## 💡 Key Takeaways

✅ Use `Result<T, E>` for recoverable errors  
✅ Use `panic!` for unrecoverable errors  
✅ `match` for custom error handling  
✅ `.expect()` for quick prototyping (crashes on error)  
✅ Always validate user input  
✅ `continue` to retry on invalid input  
✅ `?` operator propagates errors upward

---

**Next:** [Lesson 7: Final Game Integration](./07_final_game.md)
