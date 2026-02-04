# Lesson 4: Mutable References

## 🎯 Creating Mutable References

```rust
let mut s = String::from("hello");
change(&mut s);

fn change(s: &mut String) {
    s.push_str(", world");
}
```

---

## ⚠️ The Rules

### Rule 1: Only ONE mutable reference at a time

```rust
let mut s = String::from("hello");

let r1 = &mut s;
let r2 = &mut s;  // ❌ Error!

println!("{}, {}", r1, r2);
```

**Why?** Prevents data races at compile time!

**Fix with scopes:**
```rust
let mut s = String::from("hello");

{
    let r1 = &mut s;
}  // r1 goes out of scope

let r2 = &mut s;  // ✅ OK
```

---

### Rule 2: Can't mix mutable and immutable

```rust
let mut s = String::from("hello");

let r1 = &s;      // ✅ OK
let r2 = &s;      // ✅ OK
let r3 = &mut s;  // ❌ Error!

println!("{}, {}, {}", r1, r2, r3);
```

**Why?** Readers don't expect value to change!

---

## 🎯 Non-Lexical Lifetimes (NLL)

```rust
let mut s = String::from("hello");

let r1 = &s;
let r2 = &s;
println!("{} and {}", r1, r2);
// r1 and r2 no longer used after this

let r3 = &mut s;  // ✅ OK!
println!("{}", r3);
```

**Compiler is smart:** References' scopes end at last use!

---

## 💡 Common Patterns

**Modify and return:**
```rust
fn append_world(s: &mut String) {
    s.push_str(" world");
}

let mut text = String::from("hello");
append_world(&mut text);
println!("{}", text);  // "hello world"
```

**Multiple mutable borrows (not simultaneous):**
```rust
let mut s = String::from("hello");

modify(&mut s);
modify(&mut s);  // ✅ OK - sequential,not simultaneous
```

---

**Next:** [Slices](./05_slices.md)
