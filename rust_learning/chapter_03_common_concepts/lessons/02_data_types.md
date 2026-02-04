# Lesson 2: Data Types in Depth

## 🎯 Objective
Master all Rust data types and type conversion.

---

## 📊 Scalar Types

### Integers
- **Signed:** i8, i16, i32, i64, i128, isize
- **Unsigned:** u8, u16, u32, u64, u128, usize

```rust
let x: i32 = -42;
let y: u32 = 42;
let z = 100; // i32 by default
```

**Type suffixes:**
```rust
let a = 57u8;
let b = 1000i32;
```

### Floating Point
```rust
let x = 2.0;     // f64 by default
let y: f32 = 3.0;
```

### Boolean
```rust
let t = true;
let f: bool = false;
```

### Character
```rust
let c = 'z';
let emoji = '😻';
let chinese = '中';
```

**Note:** 4 bytes (Unicode), not 1 byte like C!

---

## 📦 Compound Types

### Tuples
```rust
let tup: (i32, f64, u8) = (500, 6.4, 1);

// Destructuring
let (x, y, z) = tup;

// Accessing
let five_hundred = tup.0;
let six_point_four = tup.1;
```

### Arrays
```rust
let a = [1, 2, 3, 4, 5];
let months = ["Jan", "Feb", "Mar"];

// With type annotation
let a: [i32; 5] = [1, 2, 3, 4, 5];

// Initialize with same value
let a = [3; 5];  // [3, 3, 3, 3, 3]
```

**Accessing:**
```rust
let first = a[0];
let second = a[1];
```

---

## 🔄 Type Conversion

### Explicit Casting
```rust
let x = 5;
let y = x as f64;  // 5.0

let a = 10.5;
let b = a as i32;  // 10 (truncates)
```

### From/Into Traits
```rust
let num = 5;
let num: i64 = num.into();  // Implicit conversion
```

---

## 🎯 Type Aliases
```rust
type Kilometers = i32;

let x: Kilometers = 5;
```

---

**Next:** [Functions](./03_functions.md)
