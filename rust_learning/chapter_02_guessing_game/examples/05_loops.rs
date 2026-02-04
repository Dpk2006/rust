fn main() {
    println!("=== Loops in Rust ===\n");
    
    // Example 1: Basic loop with break
    println!("Example 1: Loop with break");
    let mut count = 0;
    loop {
        count += 1;
        print!("{} ", count);
        if count >= 5 {
            break;
        }
    }
    println!("\n");
    
    // Example 2: Loop returning value
    println!("Example 2: Loop returns value");
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2;
        }
    };
    println!("Result: {}\n", result);
    
    // Example 3: While loop
    println!("Example 3: While loop countdown");
    let mut number = 5;
    while number != 0 {
        print!("{}... ", number);
        number -= 1;
    }
    println!("GO!\n");
    
    // Example 4: For loop with range
    println!("Example 4: For loop 1-5");
    for i in 1..=5 {
        print!("{} ", i);
    }
    println!("\n");
    
    // Example 5: For loop reversed
    println!("Example 5: Reverse iteration");
    for i in (1..=5).rev() {
        print!("{} ", i);
    }
    println!("\n");
    
    // Example 6: Continue
    println!("Example 6: Continue (odd numbers only)");
    for i in 1..=10 {
        if i % 2 == 0 {
            continue;
        }
        print!("{} ", i);
    }
    println!("\n");
    
    // Example 7: Nested loops with labels
    println!("Example 7: Nested loops with labels");
    'outer: for i in 1..=3 {
        'inner: for j in 1..=3 {
            print!("({},{}) ", i, j);
            if i == 2 && j == 2 {
                break 'outer;
            }
        }
        println!();
    }
    
    println!("\n✅ Complete!");
}
