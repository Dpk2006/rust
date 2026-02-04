# Lesson 6: Loops in Detail

## 🎯 Three Loop Types

---

## ♾️ The `loop` Keyword

**Infinite loop until break:**
```rust
loop {
    println!("Forever!");
    break;  // Exit
}
```

**Returning values:**
```rust
let result = loop {
    counter += 1;
    if counter == 10 {
        break counter * 2;
    }
};
```

**Loop labels:**
```rust
'outer: loop {
    'inner: loop {
        break 'outer;  // Break outer loop
    }
}
```

---

## 🔄 While Loops

```rust
let mut number = 3;
while number != 0 {
    println!("{}!", number);
    number -= 1;
}
```

---

## 🔢 For Loops

**Range:**
```rust
for i in 1..5 {
    println!("{}", i);  // 1, 2, 3, 4
}

for i in 1..=5 {
    println!("{}", i);  // 1, 2, 3, 4, 5
}
```

**Reverse:**
```rust
for i in (1..=5).rev() {
    println!("{}", i);  // 5, 4, 3, 2, 1
}
```

**Array iteration:**
```rust
let a = [10, 20, 30];
for element in a {
    println!("{}", element);
}
```

---

## 🎯 Break and Continue

```rust
for i in 1..=10 {
    if i % 2 == 0 {
        continue;  // Skip even
    }
    if i > 7 {
        break;  // Stop at 7
    }
    println!("{}", i);  // 1, 3, 5, 7
}
```

---

**Next:** [DSA: Arrays](./07_dsa_arrays.md)
