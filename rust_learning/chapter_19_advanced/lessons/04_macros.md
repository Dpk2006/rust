# Lesson 4: Macros

## 🎯 Declarative Macros with `macro_rules!`

```rust
#[macro_export]
macro_rules! vec {
    ( $( $x:expr ),* ) => {
        {
            let mut temp_vec = Vec::new();
            $(
                temp_vec.push($x);
            )*
            temp_vec
        }
    };
}
```

**Pattern Matching:**
- `$x:expr` - matches any Rust expression
- `$(...),*` - zero or more repetitions

## 🎯 Procedural Macros
Three types:

### 1. Custom #[derive]
```rust
use proc_macro;

#[proc_macro_derive(HelloMacro)]
pub fn hello_macro_derive(input: TokenStream) -> TokenStream {
    // Parse input and generate code
}
```

### 2. Attribute-like
```rust
#[route(GET, "/")]
fn index() { }
```

### 3. Function-like
```rust
let sql = sql!(SELECT * FROM posts WHERE id=1);
```

## 🆚 Macros vs Functions

**Macros:**
- Can take variable number of parameters
- Expand before compilation
- More complex to write
- Can generate code

**Functions:**
- Fixed number of parameters
- Called at runtime
- Easier to write
- Can't generate code

## 📝 Example: Simple Macro
```rust
macro_rules! say_hello {
    () => {
        println!("Hello!");
    };
}

say_hello!();  // Prints "Hello!"
```
