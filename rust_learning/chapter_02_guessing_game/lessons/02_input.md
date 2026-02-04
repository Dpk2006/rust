# Lesson 2: User Input in Rust

## 🎯 Objective
Master reading user input from the console.

---

## 📖 Reading Input

In Rust, we use `std::io` (standard input/output) library.

### Basic Input Pattern

```rust
use std::io;

fn main() {
    let mut input = String::new();
    
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
        
    println!("You entered: {}", input);
}
```

---

## 🔍 Understanding Each Part

### `use std::io;`
- Brings `io` module into scope
- `std` is the standard library
- `io` handles input/output operations

### `String::new()`
- Creates an empty, growable string
- `String` is heap-allocated (can grow)
- `new()` is an **associated function** (like static method)

### `mut` Keyword
- Makes variable mutable (changeable)
- Without `mut`, variables are immutable by default
- Input must be mutable to store data

### `io::stdin()`
- Returns handle to standard input stream
- Like `sys.stdin` in Python or `cin` in C++

### `.read_line(&mut input)`
- Method that reads one line
- `&mut input` is a **mutable reference**
- Appends input to the string (doesn't overwrite)

### `.expect("Failed to read line")`
- Handles potential errors
- If reading fails, program crashes with this message
- `read_line` returns `Result<T, E>` type

---

## 📚 The `Result` Type

`read_line` returns a `Result` enum:

```rust
enum Result<T, E> {
    Ok(T),      // Success, contains value
    Err(E),     // Failure, contains error
}
```

**Why?** Input operations can fail:
- No more input (EOF)
- Permission errors
- I/O errors

### Handling Results

**Method 1: `.expect()`** (crashes on error)
```rust
io::stdin()
    .read_line(&mut input)
    .expect("Failed to read");
```

**Method 2: `match`** (handle gracefully)
```rust
match io::stdin().read_line(&mut input) {
    Ok(_) => println!("Success!"),
    Err(e) => println!("Error: {}", e),
}
```

**Method 3: `?` operator** (propagate error)
```rust
// In a function that returns Result
io::stdin().read_line(&mut input)?;
```

---

## 🎨 Input with Prompts

```rust
use std::io;

fn main() {
    println!("What's your name?");
    
    let mut name = String::new();
    io::stdin()
        .read_line(&mut name)
        .expect("Failed to read name");
    
    // Trim removes whitespace/newline
    let name = name.trim();
    
    println!("Hello, {}!", name);
}
```

---

## ⚠️ Important: Trimming Input

Input includes the newline character!

```rust
let mut input = String::new();
io::stdin().read_line(&mut input).expect("Failed");

println!("'{}'", input);        // 'hello\n'
println!("'{}'", input.trim()); // 'hello'
```

**Always trim when processing input!**

---

## 🔢 Converting Input to Numbers

```rust
use std::io;

fn main() {
    println!("Enter a number:");
    
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read");
    
    // Parse to integer
    let number: i32 = input.trim().parse()
        .expect("Please enter a number!");
    
    println!("You entered: {}", number);
    println!("Double: {}", number * 2);
}
```

### `.parse()`
- Converts string to another type
- Must specify type: `let number: i32 = ...`
- Returns `Result<T, E>` (can fail!)
- Works for: i32, u32, f64, bool, etc.

---

## 💡 Type Annotations

Rust needs to know the target type:

```rust
// Method 1: Type annotation
let number: i32 = input.trim().parse().expect("Invalid");

// Method 2: Turbofish syntax
let number = input.trim().parse::<i32>().expect("Invalid");
```

---

## 🧪 Complete Example

```rust
use std::io;

fn main() {
    println!("=== Calculator ===");
    
    println!("Enter first number:");
    let mut num1 = String::new();
    io::stdin().read_line(&mut num1).expect("Failed");
    let num1: f64 = num1.trim().parse().expect("Invalid number");
    
    println!("Enter second number:");
    let mut num2 = String::new();
    io::stdin().read_line(&mut num2).expect("Failed");
    let num2: f64 = num2.trim().parse().expect("Invalid number");
    
    println!("\n{} + {} = {}", num1, num2, num1 + num2);
    println!("{} * {} = {}", num1, num2, num1 * num2);
}
```

---

## ✅ Try It

Run the example:
```bash
cargo run --example 02_input
```

---

## 💡 Key Takeaways

✅ Use `std::io::stdin()` for input  
✅ Variables must be `mut` to store input  
✅ `read_line()` appends to string  
✅ Always `.trim()` to remove newline  
✅ Use `.parse()` to convert strings to numbers  
✅ Handle errors with `.expect()` or `match`  
✅ Specify type when parsing: `: i32` or `::<i32>`

---

**Next:** [Lesson 3: Random Numbers](./03_random.md)
