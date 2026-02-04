# Lesson 3: HashMaps (The Dictionary)

## 🗺️ Key-Value Storage
```rust
use std::collections::HashMap;

let mut scores = HashMap::new();

scores.insert(String::from("Blue"), 10);
scores.insert(String::from("Yellow"), 50);
```

## 🔍 Accessing Values
```rust
let team_name = String::from("Blue");
let score = scores.get(&team_name).copied().unwrap_or(0);
```
- `get` returns `Option<&V>`.
- `copied` turns `Option<&i32>` into `Option<i32>`.
- `unwrap_or` handles the `None` case.

## 🔄 Updating
**Overwriting:**
`scores.insert("Blue", 25);` (Replaces old value)

**Only if missing:**
`scores.entry("Blue").or_insert(50);` (Only inserts if key doesn't exist)

This is extremely common in counting algorithms!
```rust
let text = "hello world wonderful world";
let mut map = HashMap::new();

for word in text.split_whitespace() {
    let count = map.entry(word).or_insert(0);
    *count += 1;
}
```
