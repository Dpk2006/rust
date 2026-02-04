# Lesson 2: Variables and Data Types

## 🎯 Objective
Learn how to create variables, understand Rust's data types, and use advanced printing features.

---

## 📖 Part 1: Variables in Rust

### Basic Variable Declaration

```rust
let name = "Rustacean";
let age = 25;
let height = 5.9;
let is_learning = true;
```

**Key Points:**
- `let` keyword creates a variable
- Rust **infers** the type automatically
- Variables are **immutable by default** (can't be changed)

### Immutable vs Mutable

```rust
let x = 5;
// x = 6;  // ❌ Error! Cannot mutate immutable variable

let mut y = 5;
y = 6;     // ✅ OK! Variable is mutable
```

---

## 🔢 Part 2: Data Types in Detail

Rust is **statically typed** - every variable has a type known at compile time.

### Integer Types

Integers are numbers without decimal points.

#### Signed Integers (can be negative)

| Type | Size | Range |
|------|------|-------|
| `i8` | 8-bit | -128 to 127 |
| `i16` | 16-bit | -32,768 to 32,767 |
| `i32` | 32-bit | -2,147,483,648 to 2,147,483,647 |
| `i64` | 64-bit | -9,223,372,036,854,775,808 to 9,223,372,036,854,775,807 |
| `i128` | 128-bit | Huge range! |
| `isize` | arch | 32-bit on 32-bit systems, 64-bit on 64-bit systems |

**Default:** When you write `let x = 5;`, Rust defaults to `i32`.

#### Unsigned Integers (only positive)

| Type | Size | Range |
|------|------|-------|
| `u8` | 8-bit | 0 to 255 |
| `u16` | 16-bit | 0 to 65,535 |
| `u32` | 32-bit | 0 to 4,294,967,295 |
| `u64` | 64-bit | 0 to 18,446,744,073,709,551,615 |
| `u128` | 128-bit | Massive range! |
| `usize` | arch | Same as `isize` but unsigned |

**Examples:**
```rust
let a: i8 = -10;      // 8-bit signed
let b: u8 = 255;      // 8-bit unsigned (max value)
let c: i32 = -1000;   // 32-bit signed (default)
let d: u64 = 1000000; // 64-bit unsigned
```

### When to Use Each Type?

- **`i32`** - Default, use for most integers
- **`u8`** - Bytes, ASCII characters, small positive numbers
- **`i64`/`u64`** - Large numbers (timestamps, file sizes)
- **`usize`** - Array indexing, collection sizes
- **`i8`/`u8`** - Memory-constrained situations, network protocols

### Integer Literals

```rust
let decimal = 98_222;       // Decimal (underscores for readability)
let hex = 0xff;             // Hexadecimal
let octal = 0o77;           // Octal
let binary = 0b1111_0000;   // Binary
let byte = b'A';            // Byte (u8 only)
```

---

### Floating-Point Types

Numbers with decimal points.

| Type | Size | Precision |
|------|------|-----------|
| `f32` | 32-bit | ~6-7 decimal digits |
| `f64` | 64-bit | ~15-16 decimal digits |

**Default:** `f64` (same speed as `f32` on modern CPUs, more precise)

```rust
let x = 2.0;      // f64 (default)
let y: f32 = 3.0; // f32 (explicit)
```

**Special values:**
```rust
let inf = f64::INFINITY;
let neg_inf = f64::NEG_INFINITY;
let not_a_number = f64::NAN;
```

---

### Boolean Type

```rust
let is_rust_awesome: bool = true;
let is_easy = false;
```

Only two values: `true` or `false`  
Size: 1 byte

---

### Character Type

```rust
let letter: char = 'A';
let emoji: char = '😀';
let zh_char: char = '中';
```

**Important:**
- Use **single quotes** for `char`
- Use **double quotes** for strings
- Size: 4 bytes (Unicode scalar value)
- Can represent any Unicode character!

```rust
let c = 'z';
let heart = '❤';
```

---

## 🎨 Part 3: Type Annotations

You can explicitly specify types:

```rust
let x: i32 = 5;              // Explicit i32
let y: f64 = 3.14;           // Explicit f64
let name: &str = "Alice";    // String slice
let is_ready: bool = true;   // Boolean
```

**When to use explicit types:**
- When the compiler can't infer
- For clarity
- When you need a specific type

---

## ⚠️ Part 4: Integer Overflow

What happens when you exceed a type's range?

```rust
let x: u8 = 255;
// let y: u8 = 256;  // ❌ Compile error!
```

**In debug mode:** Rust panics (crashes) on overflow  
**In release mode:** Wraps around (255 + 1 = 0)

**Handle overflow explicitly:**
```rust
let x: u8 = 200;

// Methods to handle overflow:
let (result, overflowed) = x.overflowing_add(100);  // (44, true)
let wrapped = x.wrapping_add(100);                  // 44
let saturated = x.saturating_add(100);              // 255 (max value)
let checked = x.checked_add(100);                   // None
```

---

## 🖨️ Part 5: Printing Variables

### Basic Placeholder
```rust
println!("Name: {}", name);
```

The `{}` is replaced by the variable value.

### Multiple Values
```rust
println!("{} is {} years old", name, age);
```

### Named Parameters
```rust
println!("{name} is learning Rust: {is_learning}");
```

### Debug Printing

For types that don't have nice display formatting:

```rust
println!("{:?}", (name, age, height));      // Debug
println!("{:#?}", (name, age, height));     // Pretty debug
```

---

## 🎨 Part 6: Number Formatting

### Decimal Places
```rust
let pi = 3.14159265359;
println!("{:.2}", pi);   // 3.14
println!("{:.4}", pi);   // 3.1416
```

### Different Bases
```rust
let num = 42;
println!("{}", num);     // 42 (decimal)
println!("{:b}", num);   // 101010 (binary)
println!("{:x}", num);   // 2a (hexadecimal lowercase)
println!("{:X}", num);   // 2A (hexadecimal uppercase)
println!("{:o}", num);   // 52 (octal)
```

### Padding and Alignment
```rust
let x = 5;
println!("{:5}", x);     // "    5" (right-aligned, width 5)
println!("{:<5}", x);    // "5    " (left-aligned)
println!("{:^5}", x);    // "  5  " (centered)
println!("{:05}", x);    // "00005" (zero-padded)
```

---

## ✅ Try It Yourself

Run the example:
```bash
cargo run --example 02_variables
```

---

## 🧪 Experiments

Try these in the example file:

1. **Integer limits:**
   ```rust
   println!("u8 max: {}", u8::MAX);
   println!("i8 min: {}", i8::MIN);
   ```

2. **Different types:**
   ```rust
   let small: i8 = 100;
   let big: i64 = 100;
   // let sum = small + big;  // ❌ Error! Different types
   let sum = small as i64 + big;  // ✅ Cast to same type
   ```

3. **Type size:**
   ```rust
   use std::mem;
   println!("i32 size: {} bytes", mem::size_of::<i32>());
   println!("f64 size: {} bytes", mem::size_of::<f64>());
   ```

---

## 💡 Key Takeaways

✅ Variables are **immutable by default** (use `mut` for mutable)  
✅ **Integer types:** i8, i16, i32, i64, i128, u8, u16, u32, u64, u128  
✅ **Float types:** f32, f64  
✅ Default integer: **i32**, Default float: **f64**  
✅ **char** is 4 bytes and supports Unicode  
✅ Use **type annotations** when needed: `let x: u32 = 5;`  
✅ Handle overflow with `checked_`, `wrapping_`, `saturating_` methods  

---

## 📚 Type Conversion

```rust
let x: i32 = 10;
let y: i64 = x as i64;      // Cast to i64
let z: f64 = x as f64;      // Cast to f64

let a: f64 = 3.7;
let b: i32 = a as i32;      // 3 (truncates, doesn't round!)
```

**Warning:** Casting can lose data or truncate values!

---

## 🔍 Quick Reference Table

| Category | Types | Default | Example |
|----------|-------|---------|---------|
| Signed Int | i8, i16, i32, i64, i128, isize | i32 | `let x: i32 = -10;` |
| Unsigned Int | u8, u16, u32, u64, u128, usize | - | `let x: u8 = 255;` |
| Float | f32, f64 | f64 | `let x: f64 = 3.14;` |
| Boolean | bool | - | `let x: bool = true;` |
| Character | char | - | `let x: char = '❤';` |

---

**Next:** [Lesson 3: Comments](./03_comments_lesson.md)
