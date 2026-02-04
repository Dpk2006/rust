# Lesson 3: Functions in Depth

## 🎯 Objective
Master function syntax, parameters, and return values.

---

## 📖 Basic Function Syntax

```rust
fn function_name(param1: Type1, param2: Type2) -> ReturnType {
    // function body
}
```

---

## 🎯 Parameters

```rust
fn print_number(x: i32) {
    println!("The number is: {}", x);
}

fn add(a: i32, b: i32) -> i32 {
    a + b  // No semicolon = return value
}
```

**Type annotations are required!**

---

## 🔄 Return Values

### Implicit Return (no semicolon)
```rust
fn five() -> i32 {
    5  // Returns 5
}
```

### Explicit Return
```rust
fn five() -> i32 {
    return 5;
}
```

### Early Return
```rust
fn is_even(n: i32) -> bool {
    if n % 2 == 0 {
        return true;
    }
    false
}
```

---

## 📝 Statements vs Expressions

**Statement:** Performs action, no return value
```rust
let x = 5;  // Statement
```

**Expression:** Evaluates to a value
```rust
5 + 6  // Expression
{
    let x = 3;
    x + 1  // Expression (no semicolon!)
}
```

---

## 💡 Function Examples

```rust
fn main() {
    println!("Result: {}", add(5, 3));
    println!("Max: {}", max(10, 20));
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn max(a: i32, b: i32) -> i32 {
    if a > b {
        a
    } else {
        b
    }
}
```

**Next:** [Comments](./04_comments.md)
