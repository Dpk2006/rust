# Lesson 2: Advanced Traits

## 🎯 Associated Types
Define placeholder types in traits.

```rust
pub trait Iterator {
    type Item;  // Associated type
    
    fn next(&mut self) -> Option<Self::Item>;
}

impl Iterator for Counter {
    type Item = u32;  // Concrete type
    
    fn next(&mut self) -> Option<Self::Item> {
        // ...
    }
}
```

**vs Generics:**
- Associated types: One implementation per type
- Generics: Multiple implementations possible

## 🎯 Default Generic Type Parameters
```rust
trait Add<Rhs=Self> {  // Default to Self
    type Output;
    fn add(self, rhs: Rhs) -> Self::Output;
}

// Use default
impl Add for Point {
    type Output = Point;
    fn add(self, other: Point) -> Point {
        // ...
    }
}

// Override default
impl Add<Meters> for Millimeters {
    type Output = Millimeters;
    fn add(self, other: Meters) -> Millimeters {
        // ...
    }
}
```

## 🎯 Fully Qualified Syntax
When multiple traits have same method name:

```rust
trait Pilot {
    fn fly(&self);
}

trait Wizard {
    fn fly(&self);
}

struct Human;

impl Pilot for Human {
    fn fly(&self) { println!("Captain speaking."); }
}

impl Wizard for Human {
    fn fly(&self) { println!("Up!"); }
}

impl Human {
    fn fly(&self) { println!("*waving arms*"); }
}

fn main() {
    let person = Human;
    person.fly();  // Calls Human::fly
    Pilot::fly(&person);  // Calls Pilot::fly
    Wizard::fly(&person);  // Calls Wizard::fly
    
    // Fully qualified
    <Human as Pilot>::fly(&person);
}
```

## 🎯 Supertraits
```rust
trait OutlinePrint: fmt::Display {  // Display is supertrait
    fn outline_print(&self) {
        println!("* {} *", self);  // Can use Display's to_string
    }
}
```

## 🎯 Newtype Pattern
Implement external trait on external type:

```rust
struct Wrapper(Vec<String>);

impl fmt::Display for Wrapper {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}
```
