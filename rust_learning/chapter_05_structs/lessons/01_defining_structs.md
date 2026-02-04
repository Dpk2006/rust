# Lesson 1: Defining Structs

## 🎯 What is a Struct?
A `struct` (structure) allows you to name and package related data.

```rust
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}
```

## 🔨 Creating an Instance
```rust
fn main() {
    let user1 = User {
        email: String::from("someone@example.com"),
        username: String::from("someusername123"),
        active: true,
        sign_in_count: 1,
    };
}
```

## 🔄 Mutable Structs
If the instance is mutable, the fields are mutable.
```rust
let mut user1 = User { ... };
user1.email = String::from("another@example.com");
```
**Note:** valid Rust code requires the *entire* instance to be mutable. You can't just mark one field `mut`.

## ⏭️ Struct Update Syntax
Reuse data from another instance!
```rust
let user2 = User {
    email: String::from("another@example.com"),
    ..user1 // Copy remaining fields from user1
};
```
