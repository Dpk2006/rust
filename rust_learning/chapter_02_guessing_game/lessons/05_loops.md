# Lesson 5: Loops and Control Flow

## 🎯 Objective
Master Rust's loop constructs to create interactive programs.

---

## 🔁 Three Types of Loops

Rust has three loop keywords:
1. `loop` - Infinite loop (until `break`)
2. `while` - Conditional loop
3. `for` - Iterator loop

---

## ♾️ The `loop` Keyword

Runs forever until explicitly stopped with `break`.

### Basic Loop

```rust
fn main() {
    let mut count = 0;
    
    loop {
        count += 1;
        println!("Count: {}", count);
        
        if count >= 5 {
            break;  // Exit the loop
        }
    }
    
    println!("Done!");
}
```

### Why `loop` instead of `while true`?

`loop` is more idiomatic and compiler-optimized!

```rust
// ✅ Rust way
loop {
    // ...
    if done { break; }
}

// ❌ Less idiomatic
while true {
    // ...
    if done { break; }
}
```

---

## 🎯 Returning Values from Loops

Loops can return values with `break`:

```rust
fn main() {
    let mut counter = 0;
    
    let result = loop {
        counter += 1;
        
        if counter == 10 {
            break counter * 2;  // Returns 20
        }
    };
    
    println!("Result: {}", result);  // 20
}
```

---

## 🔄 The `continue` Keyword

Skips rest of current iteration, starts next one:

```rust
fn main() {
    for num in 1..=10 {
        if num % 2 == 0 {
            continue;  // Skip even numbers
        }
        println!("{}", num);  // Only prints odd numbers
    }
}
```

**Output:** 1, 3, 5, 7, 9

---

## 🔁 While Loops

Runs while condition is true:

```rust
fn main() {
    let mut number = 3;
    
    while number != 0 {
        println!("{}!", number);
        number -= 1;
    }
    
    println!("LIFTOFF!");
}
```

### Infinite Input Loop

```rust
use std::io;

fn main() {
    loop {
        println!("Enter 'quit' to exit:");
        
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed");
        
        if input.trim() == "quit" {
            break;
        }
        
        println!("You entered: {}", input.trim());
    }
}
```

---

## 🔢 For Loops

Best for iterating over collections or ranges:

### Range Iteration

```rust
fn main() {
    // Exclusive range (1 to 4)
    for i in 1..5 {
        println!("{}", i);  // 1, 2, 3, 4
    }
    
    // Inclusive range (1 to 5)
    for i in 1..=5 {
        println!("{}", i);  // 1, 2, 3, 4, 5
    }
}
```

### Array Iteration

```rust
fn main() {
    let numbers = [10, 20, 30, 40, 50];
    
    for num in numbers {
        println!("{}", num);
    }
}
```

### Reverse Iteration

```rust
fn main() {
    for i in (1..=5).rev() {
        println!("{}", i);  // 5, 4, 3, 2, 1
    }
}
```

---

## 🏷️ Loop Labels

Label loops to break/continue specific ones:

```rust
fn main() {
    'outer: loop {
        println!("Outer loop");
        
        'inner: loop {
            println!("Inner loop");
            break 'outer;  // Breaks outer loop!
        }
        
        println!("This never prints");
    }
    
    println!("Exited outer loop");
}
```

**Use cases:**
- Nested loops
- Complex control flow
- Breaking multiple levels

---

## 🎮 Practical Example: Guessing Game Loop

```rust
use std::io;  
use std::cmp::Ordering;
use rand::Rng;

fn main() {
    let secret = rand::thread_rng().gen_range(1..=100);
    let mut attempts = 0;
    
    loop {
        println!("Guess the number (1-100):");
        
        let mut guess = String::new();
        io::stdin().read_line(&mut guess).expect("Failed");
        
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a number!");
                continue;  // Skip rest, ask again
            }
        };
        
        attempts += 1;
        
        match guess.cmp(&secret) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win in {} attempts!", attempts);
                break;  // Exit loop
            }
        }
    }
}
```

---

## 📊 Loop Comparison Table

| Loop Type | When to Use | Example |
|-----------|-------------|---------|
| `loop` | Unknown iterations, need to return value | Game loop, retry logic |
| `while` | Condition-based repetition | While not done |
| `for` | Known iterations, collections | Process each item |

---

## ⚡ Performance Tips

### ✅ Good: For loop
```rust
let numbers = [1, 2, 3, 4, 5];
for num in numbers {
    println!("{}", num);
}
```

### ❌ Bad: Manual indexing
```rust
let numbers = [1, 2, 3, 4, 5];
let mut i = 0;
while i < numbers.len() {
    println!("{}", numbers[i]);
    i += 1;
}
```

**Why?** For loops are:
- Safer (no index out of bounds)
- Clearer intent
- Easier to optimize

---

## 🎯 Common Patterns

### Input Validation Loop

```rust
use std::io;

fn get_number() -> i32 {
    loop {
        println!("Enter a number:");
        
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed");
        
        match input.trim().parse() {
            Ok(num) => return num,  // Valid, return it
            Err(_) => println!("Invalid! Try again."),
        }
    }
}
```

### Countdown

```rust
for i in (1..=3).rev() {
    println!("{}...", i);
}
println!("GO!");
```

### Table Generation

```rust
for i in 1..=10 {
    println!("{} x 5 = {}", i, i * 5);
}
```

---

## ✅ Try It

Run the example:
```bash
cargo run --example 05_loops
```

---

## 💡 Key Takeaways

✅ `loop` for infinite loops (use `break` to exit)  
✅ `while` for condition-based loops  
✅ `for` for iterating collections/ranges  
✅ `break` exits loop  
✅ `continue` skips to next iteration  
✅ `loop` can return values with `break value`  
✅ Label loops with `'name:` for nested control  
✅ `..` is exclusive, `..=` is inclusive  
✅ `.rev()` reverses iteration

---

**Next:** [Lesson 6: Error Handling](./06_error_handling.md)
