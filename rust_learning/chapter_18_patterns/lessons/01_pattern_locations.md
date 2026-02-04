# Lesson 1: All the Places Patterns Can Be Used

## 🎯 Pattern Locations

### 1. match Arms
```rust
match VALUE {
    PATTERN => EXPRESSION,
    PATTERN => EXPRESSION,
}
```

### 2. if let
```rust
if let PATTERN = VALUE {
    // code
}
```

### 3. while let
```rust
while let PATTERN = VALUE {
    // code
}
```

### 4. for Loops
```rust
for PATTERN in ITERATOR {
    // code
}

// Example
for (index, value) in vec.iter().enumerate() {
    println!("{}: {}", index, value);
}
```

### 5. let Statements
```rust
let PATTERN = EXPRESSION;

// Examples
let x = 5;
let (x, y, z) = (1, 2, 3);
```

### 6. Function Parameters
```rust
fn print_coordinates(&(x, y): &(i32, i32)) {
    println!("({}, {})", x, y);
}

let point = (3, 5);
print_coordinates(&point);
```
