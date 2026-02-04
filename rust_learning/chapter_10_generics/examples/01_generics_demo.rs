use std::fmt::Display;

// Generic function example
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

// Generic struct
#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

// Trait definition
trait Summary {
    fn summarize(&self) -> String;
}

struct Article {
    title: String,
    content: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("{}: {}...", self.title, &self.content[..20])
    }
}

// Function with trait bounds
fn notify<T: Summary + Display>(item: &T) {
    println!("New item: {}", item.summarize());
}

// Lifetime example
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

fn main() {
    println!("=== Generics, Traits, Lifetimes Demo ===\n");
    
    // Generics
    println!("Generic Functions:");
    let numbers = vec![34, 50, 25, 100, 65];
    println!("Largest number: {}", largest(&numbers));
    
    let chars = vec!['y', 'm', 'a', 'q'];
    println!("Largest char: {}", largest(&chars));
    
    // Generic structs
    println!("\nGeneric Structs:");
    let integer_point = Point { x: 5, y: 10 };
    let float_point = Point { x: 1.0, y: 4.0 };
    println!("Integer point: {:?}", integer_point);
    println!("Float point: {:?}", float_point);
    
    // Lifetimes
    println!("\nLifetimes:");
    let string1 = String::from("long string is long");
    let string2 = "xyz";
    let result = longest(string1.as_str(), string2);
    println!("Longest string: {}", result);
    
    println!("\n✅ Complete!");
}
