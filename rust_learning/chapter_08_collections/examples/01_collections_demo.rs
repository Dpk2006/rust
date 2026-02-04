use std::collections::HashMap;

fn main() {
    println!("=== Vector Demo ===\n");
    
    let mut v = vec![1, 2, 3, 4, 5];
    v.push(6);
    v.push(7);
    
    println!("Vector: {:?}", v);
    println!("Length: {}", v.len());
    println!("Third element: {}", v[2]);
    
    for i in &v {
        println!("{}", i);
    }
    
    // HashMap demo
    println!("\n=== HashMap Demo ===\n");
    
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);
    
    let team_name = String::from("Blue");
    match scores.get(&team_name) {
        Some(&score) => println!("Blue score: {}", score),
        None => println!("No score"),
    }
    
    for (key, value) in &scores {
        println!("{}: {}", key, value);
    }
    
    // Word count
    println!("\n=== Word Count ===");
    let text = "hello world wonderful world";
    let mut map = HashMap::new();
    
    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }
    
    println!("{:?}", map);
    
    println!("\n✅ Complete!");
}
