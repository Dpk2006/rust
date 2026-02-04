# Exercise Solutions - Chapter 1

> ⚠️ **Try to solve the exercises yourself first!** Only look here if you're stuck.

Run exercises with: `cargo test`

---

## Exercise 1: Fix the Hello World

**Problem:** Fix the function call to make it a macro call.

**Solution:**
```rust
#[test]
fn exercise_01_hello_world() {
    println!("Hello, Rust!");  // Add the ! to make it a macro
}
```

**Key Point:** `println!` is a macro (note the `!`), not a regular function.

---

## Exercise 2: Print with Variables

**Problem:** Print "Rust was released in 2015" using the `language` and `year` variables.

**Solution:**
```rust
#[test]
fn exercise_02_print_variable() {
    let language = "Rust";
    let year = 2015;
    
    println!("{} was released in {}", language, year);
}
```

**Alternative Solution (with named parameters):**
```rust
println!("{language} was released in {year}");
```

---

## Exercise 3: Create and Print a Variable

**Problem:** Create variable `x` with value 42 and print it.

**Solution:**
```rust
#[test]
fn exercise_03_create_variable() {
    let x = 42;
    println!("x = {}", x);
}
```

---

## Exercise 4: Debug Printing

**Problem:** Print a tuple using debug formatting.

**Solution:**
```rust
#[test]
fn exercise_04_debug_print() {
    let tuple = (1, "hello", true);
    
    println!("{:?}", tuple);
    // Or for pretty printing:
    // println!("{:#?}", tuple);
}
```

**Key Point:** Use `{:?}` for debug printing. Regular `{}` doesn't work for tuples.

---

## Exercise 5: Multiple Variables

**Problem:** Print "Alice is 30 years old and lives in New York" using the variables.

**Solution:**
```rust
#[test]
fn exercise_05_multiple_vars() {
    let name = "Alice";
    let age = 30;
    let city = "New York";
    
    println!("{} is {} years old and lives in {}", name, age, city);
}
```

**Alternative (named parameters):**
```rust
println!("{name} is {age} years old and lives in {city}");
```

---

## Exercise 6: Number Formatting

**Problem:** Print pi with exactly 2 decimal places.

**Solution:**
```rust
#[test]
fn exercise_06_format_number() {
    let pi = 3.14159265359;
    
    println!("Pi: {:.2}", pi);  // .2 means 2 decimal places
}
```

**Other formatting options:**
- `{:.3}` - 3 decimal places
- `{:.0}` - No decimal places (rounds)
- `{:10.2}` - 2 decimals, padded to width 10

---

## Exercise 7: Personal Info

**Problem:** Create variables and print personal information.

**Solution:**
```rust
#[test]
fn exercise_07_personal_info() {
    let name = "Alex";
    let age = 25;
    let fav_lang = "Rust";
    
    println!("My name is {}, I'm {} years old, and I love {}!", name, age, fav_lang);
}
```

---

## Common Mistakes to Avoid

1. **Forgetting the `!` in println**
   ```rust
   println("Hello");   // ❌ Error
   println!("Hello");  // ✅ Correct
   ```

2. **Wrong placeholder syntax**
   ```rust
   println!("Value: %s", x);  // ❌ Wrong (C-style)
   println!("Value: {}", x);  // ✅ Correct
   ```

3. **Missing semicolon**
   ```rust
   let x = 5  // ❌ Error
   let x = 5; // ✅ Correct
   ```

---

**Good job!** Once you've completed these exercises, take the [QUIZ.md](../QUIZ.md) to test your knowledge!
