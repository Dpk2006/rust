# Lesson 4: Comparing Values and Match Expressions

## 🎯 Objective
Learn to compare values and use powerful `match` control flow.

---

## 🔍 The `Ordering` Type

When comparing values, Rust uses the `std::cmp::Ordering` enum:

```rust
use std::cmp::Ordering;

enum Ordering {
    Less,       // First value is less than second
    Greater,    // First value is greater than second
    Equal,      // Values are equal
}
```

---

## 📊 Comparing Numbers

Use the `.cmp()` method:

```rust
use std::cmp::Ordering;

fn main() {
    let a = 50;
    let b = 100;
    
    match a.cmp(&b) {
        Ordering::Less => println!("{} is less than {}", a, b),
        Ordering::Greater => println!("{} is greater than {}", a, b),
        Ordering::Equal => println!("{} equals {}", a, b),
    }
}
```

**Output:** `50 is less than 100`

---

## 🎯 The `match` Expression

`match` is like `switch` but much more powerful!

### Basic Syntax

```rust
match value {
    pattern1 => expression1,
    pattern2 => expression2,
    pattern3 => expression3,
}
```

### Key Features

✅ **Exhaustive** - Must handle all cases  
✅ **Returns a value** - Can assign result  
✅ **Pattern matching** - Not just equality  
✅ **No fall-through** - Unlike C/Java switch

---

## 🔢 Practical Examples

### Example 1: Guessing Game Logic

```rust
use std::cmp::Ordering;

fn main() {
    let secret = 50;
    let guess = 75;
    
    match guess.cmp(&secret) {
        Ordering::Less => println!("Too small!"),
        Ordering::Greater => println!("Too big!"),
        Ordering::Equal => println!("You win!"),
    }
}
```

### Example 2: Match with Numbers

```rust
fn main() {
    let number = 7;
    
    match number {
        1 => println!("One!"),
        2 | 3 | 5 | 7 => println!("Prime number"),
        13..=19 => println!("Teen"),
        _ => println!("Something else"),
    }
}
```

**New syntax:**
- `2 | 3 | 5 | 7` - Match multiple values
- `13..=19` - Match range
- `_` - Catch-all pattern (like `default`)

### Example 3: Match Returns Value

```rust
fn main() {
    let number = 3;
    
    let description = match number {
        1 => "one",
        2 => "two",
        3 => "three",
        _ => "many",
    };
    
    println!("Number: {}", description);
}
```

---

## 🎨 Advanced Match Patterns

### Match with Variables

```rust
fn main() {
    let pair = (2, -2);
    
    match pair {
        (0, y) => println!("On y-axis at {}", y),
        (x, 0) => println!("On x-axis at {}", x),
        (x, y) => println!("Point at ({}, {})", x, y),
    }
}
```

### Match with Guards

```rust
fn main() {
    let num = 4;
    
    match num {
        n if n < 0 => println!("Negative"),
        n if n > 0 && n % 2 == 0 => println!("Positive and even"),
        n if n > 0 => println!("Positive and odd"),
        _ => println!("Zero"),
    }
}
```

### Destructuring

```rust
fn main() {
    let point = (3, 5);
    
    match point {
        (0, 0) => println!("Origin"),
        (x, 0) => println!("On x-axis"),
        (0, y) => println!("On y-axis"),
        (x, y) if x == y => println!("On diagonal"),
        (x, y) => println!("Elsewhere"),
    }
}
```

---

## ⚠️ Type Compatibility

Values must be the same type to compare:

```rust
let guess: i32 = 50;
let secret: i32 = 50;

// ✅ OK - same types
match guess.cmp(&secret) {
    Ordering::Equal => println!("Match!"),
    _ => println!("No match"),
}
```

```rust
let guess: i32 = 50;
let secret: u32 = 50;

// ❌ Error - different types
// match guess.cmp(&secret) { ... }  // Won't compile!
```

**Solution:** Convert types explicitly
```rust
let guess: i32 = 50;
let secret: u32 = 50;

match guess.cmp(&(secret as i32)) {
    Ordering::Equal => println!("Match!"),
    _ => println!("No match"),
}
```

---

## 🆚 Match vs if/else

### When to use `match`:
- Multiple discrete values
- Pattern matching
- Exhaustiveness checking
- Returns a value

### When to use `if/else`:
- Boolean conditions
- Range comparisons
- Complex logic

### Example: Same logic, different styles

**Using match:**
```rust
let number = 5;
let result = match number {
    0 => "zero",
    1..=9 => "single digit",
    10..=99 => "double digit",
    _ => "large",
};
```

**Using if/else:**
```rust
let number = 5;
let result = if number == 0 {
    "zero"
} else if number < 10 {
    "single digit"
} else if number < 100 {
    "double digit"
} else {
    "large"
};
```

---

## ✅ Try It

Run the example:
```bash
cargo run --example 04_comparing
```

---

## 💡 Key Takeaways

✅ `.cmp()` returns `Ordering` (Less, Greater, Equal)  
✅ `match` handles all cases exhaustively  
✅ `match` can return values  
✅ `|` matches multiple patterns  
✅ `..=` matches ranges  
✅ `_` is catch-all wildcard  
✅ Guards add conditions: `if condition`  
✅ Types must match when comparing

---

## 🎓 Why Match is Powerful

**Compile-time safety:**
```rust
match value {
    Some(x) => println!("Value: {}", x),
    // ❌ Compiler error: missing None case!
}
```

**No fall-through bugs:**
```rust
// In C/Java, forgetting 'break' causes bugs
// In Rust, each arm is separate - no break needed!
```

**Pattern destructuring:**
```rust
match some_struct {
    Point { x: 0, y: 0 } => println!("Origin"),
    Point { x, y } => println!("({}, {})", x, y),
}
```

---

**Next:** [Lesson 5: Loops and Control Flow](./05_loops.md)
