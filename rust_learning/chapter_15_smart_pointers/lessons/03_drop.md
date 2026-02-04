# Lesson 3: The Drop Trait

## 🎯 Automatic Cleanup
The `Drop` trait lets you customize what happens when a value goes out of scope.

```rust
struct CustomSmartPointer {
    data: String,
}

impl Drop for CustomSmartPointer {
    fn drop(&mut self) {
        println!("Dropping CustomSmartPointer with data `{}`!", self.data);
    }
}

fn main() {
    let c = CustomSmartPointer {
        data: String::from("my stuff"),
    };
    let d = CustomSmartPointer {
        data: String::from("other stuff"),
    };
    println!("CustomSmartPointers created.");
}  // d dropped first (LIFO), then c
```

Output:
```
CustomSmartPointers created.
Dropping CustomSmartPointer with data `other stuff`!
Dropping CustomSmartPointer with data `my stuff`!
```

## 🗑️ Early Drop with `std::mem::drop`
You can't call `drop()` directly (compiler error). Use `std::mem::drop`:

```rust
let c = CustomSmartPointer {
    data: String::from("some data"),
};

drop(c);  // Drop early

println!("CustomSmartPointer dropped before end of main.");
```

## 🎯 Use Cases
- Close file handles
- Release locks
- Free memory
- Network connections cleanup

Box, Rc, and other smart pointers use Drop to clean up resources!
