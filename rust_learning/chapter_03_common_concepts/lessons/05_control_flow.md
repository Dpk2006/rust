# Lesson 5: Control Flow with if/else

## 🎯 Objective
Master conditional logic in Rust.

---

## 📖 Basic if Expression

```rust
fn main() {
    let number = 7;
    
    if number < 5 {
        println!("condition was true");
    } else {
        println!("condition was false");
    }
}
```

---

## 🔄 else if

```rust
fn main() {
    let number = 6;
    
    if number % 4 == 0 {
        println!("divisible by 4");
    } else if number % 3 == 0 {
        println!("divisible by 3");
    } else if number % 2 == 0 {
        println!("divisible by 2");
    } else {
        println!("not divisible by 4, 3, or 2");
    }
}
```

---

## 🎯 if is an Expression

Returns a value!

```rust
fn main() {
    let condition = true;
    let number = if condition { 5 } else { 6 };
    
    println!("The value is: {}", number);  // 5
}
```

**Both arms must return same type:**
```rust
// ❌ Error: types must match
let number = if condition { 5 } else { "six" };

// ✅ OK
let number = if condition { 5 } else { 6 };
```

---

## 💡 Practical Examples

```rust
fn abs(x: i32) -> i32 {
    if x < 0 {
        -x
    } else {
        x
    }
}

fn grade(score: u32) -> char {
    if score >= 90 {
        'A'
    } else if score >= 80 {
        'B'
    } else if score >= 70 {
        'C'
    } else {
        'F'
    }
}
```

**Next:** [Loops Deep Dive](./06_loops.md)
