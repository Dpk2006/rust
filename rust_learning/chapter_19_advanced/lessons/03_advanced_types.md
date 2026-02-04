# Lesson 3: Advanced Types

## 🎯 Type Aliases
Create synonym for existing type:

```rust
type Kilometers = i32;

let x: Kilometers = 5;
let y: i32 = 5;
// x and y are same type!
```

**Useful for long types:**
```rust
type Thunk = Box<dyn Fn() + Send + 'static>;

let f: Thunk = Box::new(|| println!("hi"));
```

## 🚫 Never Type `!`
Type with no values - never returns.

```rust
fn bar() -> ! {
    // This function never returns
    panic!("Never returns!");
}

// Or infinite loop
fn forever() -> ! {
    loop {
        // ...
    }
}
```

**Use in `match`:**
```rust
let guess: u32 = match guess.trim().parse() {
    Ok(num) => num,
    Err(_) => continue,  // continue has type !
};
```

## 📏 Dynamically Sized Types (DST)
Types whose size isn't known at compile time.

```rust
// str is a DST (slice is not sized)
let s1: &str = "Hello";  // ✅ Reference has known size

// Trait objects are DST
let obj: Box<dyn Draw>;  // ✅ Box has known size
```

**`Sized` trait:**
```rust
// This bound is added implicitly
fn generic<T: Sized>(t: T) { }

// Opt-out with ?
fn generic<T: ?Sized>(t: &T) { }  // T may or may not be Sized
```
