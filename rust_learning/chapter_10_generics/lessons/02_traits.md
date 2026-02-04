# Lesson 2: Traits - Defining Shared Behavior

## 🎯 What is a Trait?

A trait defines functionality a type must have.

**Like interfaces in other languages!**

```rust
pub trait Summary {
    fn summarize(&self) -> String;
}
```

---

## 📖 Implementing Traits

```rust
pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

pub struct Tweet {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub retweet: bool,
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}
```

---

## 🎯 Default Implementations

```rust
pub trait Summary {
    fn summarize(&self) -> String {
        String::from("(Read more...)")  // Default
    }
}

// Use default
impl Summary for NewsArticle {}

// Or override
impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}
```

---

## 📊 Traits as Parameters

```rust
pub fn notify(item: &impl Summary) {
    println!("Breaking news! {}", item.summarize());
}

// Or with trait bound syntax:
pub fn notify<T: Summary>(item: &T) {
    println!("Breaking news! {}", item.summarize());
}
```

---

## 🔗 Multiple Trait Bounds

```rust
pub fn notify(item: &(impl Summary + Display)) {
    // ...
}

// Or:
pub fn notify<T: Summary + Display>(item: &T) {
    // ...
}
```

---

## 🎨 Where Clauses

For complex bounds:

```rust
// Instead of:
fn some_function<T: Display + Clone, U: Clone + Debug>(t: &T, u: &U) -> i32 {

// Use where:
fn some_function<T, U>(t: &T, u: &U) -> i32
where
    T: Display + Clone,
    U: Clone + Debug,
{
    // ...
}
```

---

## 🔄 Returning Traits

```rust
fn returns_summarizable() -> impl Summary {
    Tweet {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know"),
        reply: false,
        retweet: false,
    }
}
```

**Limitation:** Can only return one concrete type!

---

## 💡 Common Traits

**Standard library traits:**
- `Clone` - Duplicate values
- `Copy` - Stack-copy types
- `Debug` - `{:?}` formatting
- `Display` - `{}` formatting
- `PartialEq` - `==` comparison
- `Eq` - Full equality
- `PartialOrd` - `<`, `>` comparison
- `Ord` - Full ordering

---

## 🎯 Derive Macros

Automatic implementations:

```rust
#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}
```

**Next:** [Lifetimes](./03_lifetimes.md)
