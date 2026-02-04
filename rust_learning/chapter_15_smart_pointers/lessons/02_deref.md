# Lesson 2: The Deref Trait

## 🎯 Following Pointer with `*`
```rust
let x = 5;
let y = &x;

assert_eq!(5, x);
assert_eq!(5, *y);  // Dereference
```

## 📦 Box<T> as Reference
```rust
let x = 5;
let y = Box::new(x);

assert_eq!(5, *y);  // Box implements Deref!
```

## 🔧 Implementing Deref
```rust
use std::ops::Deref;

struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

let x = 5;
let y = MyBox::new(x);
assert_eq!(5, *y);  // Calls deref() behind the scenes
```

## 🎯 Deref Coercion
Automatically converts `&T` to `&U` when `T: Deref<Target=U>`.

```rust
fn hello(name: &str) {
    println!("Hello, {}!", name);
}

let m = MyBox::new(String::from("Rust"));
hello(&m);  // &MyBox<String> -> &String -> &str (automatic!)
```

Without deref coercion:
```rust
hello(&(*m)[..]);  // Ugly!
```
