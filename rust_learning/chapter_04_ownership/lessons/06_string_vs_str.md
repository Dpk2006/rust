# Lesson 6: String vs &str

## 🎯 Two String Types

### String (Owned)
- Heap-allocated
- Growable
- Owned

### &str (Borrowed)
- String slice
- View into string
- Immutable reference

---

## 📖 Creating Strings

```rust
// String
let s1 = String::from("hello");
let s2 = "hello".to_string();

// &str (string literal)
let s3 = "hello";
let s4: &str = "world";
```

---

## 🔄 Conversions

**String → &str:**
```rust
let s = String::from("hello");
let slice: &str = &s;         // Borrow as slice
let slice2: &str = &s[..];    // Full slice
let slice3: &str = s.as_str(); // Method
```

**&str → String:**
```rust
let s: &str = "hello";
let string1 = s.to_string();
let string2 = String::from(s);
```

---

## 🎯 When to Use Each

**Use String when:**
- Need to own the data
- Building/modifying strings
- Returning from functions

**Use &str when:**
- Just reading
- Function parameters (more flexible)
- String literals

---

## 💡 Best Practice

**Function parameters:**
```rust
// ✅ Good - accepts both String and &str
fn print_string(s: &str) {
    println!("{}", s);
}

let s1 = String::from("hello");
let s2 = "world";

print_string(&s1);  // Works
print_string(s2);   // Works
```

```rust
// ❌ Less flexible - only String
fn print_string(s: String) {
    println!("{}", s);
}
```

---

## 📊 Comparison Table

| Feature | String | &str |
|---------|--------|------|
| Ownership | Owned | Borrowed |
| Location | Heap | Anywhere |
| Mutable | Yes (if mut) | No |
| Size | Dynamic | Fixed |
| Creation cost | Allocates | Free |

---

## 🎓 Examples

```rust
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    
    &s[..]
}

fn main() {
    let s = String::from("hello world");
    let word = first_word(&s);  // Works
    
    let literal = "hello world";
    let word = first_word(literal);  // Also works!
}
```

---

**Next:** [DSA: Stack Memory](./07_dsa_stack.md)
