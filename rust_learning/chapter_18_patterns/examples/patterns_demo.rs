// Patterns Demo

fn main() {
    println!("=== Pattern Matching Demo ===\n");

    // Destructuring tuples
    let point = (3, 5);
    let (x, y) = point;
    println!("Point: ({}, {})", x, y);

    // Match with ranges
    let number = 13;
    match number {
        1..=12 => println!("{} is between 1 and 12", number),
        13..=19 => println!("{} is a teen", number),
        _ => println!("{} is something else", number),
    }

    // Destructuring structs
    struct Point3D { x: i32, y: i32, z: i32 }
    let origin = Point3D { x: 0, y: 0, z: 0 };
    
    match origin {
        Point3D { x: 0, y: 0, z: 0 } => println!("At origin"),
        Point3D { x, y: 0, z:0 } => println!("On x-axis at {}", x),
        Point3D { x, y, z } => println!("At ({}, {}, {})", x, y, z),
    }

    // Match guards
    let num = Some(4);
    match num {
        Some(x) if x % 2 == 0 => println!("{} is even", x),
        Some(x) => println!("{} is odd", x),
        None => println!("No number"),
    }

    // @ bindings
    enum Message {
        Hello { id: i32 },
    }

    let msg = Message::Hello { id: 5 };
    
    match msg {
        Message::Hello { id: id_variable @ 3..=7 } => {
            println!("Found id in range: {}", id_variable)
        },
        Message::Hello { id } => {
            println!("Other id: {}", id)
        },
    }
}
