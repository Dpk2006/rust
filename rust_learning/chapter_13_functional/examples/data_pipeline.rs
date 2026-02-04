// Advanced Iterator Example - Data Processing Pipeline

fn main() {
    println!("=== Data Processing with Iterators ===\n");

    // Dataset: sales data
    let sales = vec![
        ("Product A", 100),
        ("Product B", 250),
        ("Product C", 50),
        ("Product A", 150),
        ("Product B", 200),
        ("Product C", 75),
    ];

    // Example 1: Total sales
    let total: i32 = sales.iter().map(|(_, amount)| amount).sum();
    println!("Total sales: ${}", total);

    // Example 2: High-value sales (over $100)
    let high_value: Vec<_> = sales
        .iter()
        .filter(|(_, amount)| *amount > 100)
        .collect();
    println!("\nHigh-value sales: {:?}", high_value);

    // Example 3: Group by product (manual aggregation)
    use std::collections::HashMap;
    let mut product_totals: HashMap<&str, i32> = HashMap::new();
    
    for (product, amount) in &sales {
        *product_totals.entry(product).or_insert(0) += amount;
    }
    
    println!("\nProduct totals:");
    for (product, total) in &product_totals {
        println!("  {}: ${}", product, total);
    }

    // Example 4: Chaining - top product
    let top_product = product_totals
        .iter()
        .max_by_key(|(_, &total)| total)
        .map(|(product, total)| (*product, *total));
    
    if let Some((product, total)) = top_product {
        println!("\nTop product: {} with ${}", product, total);
    }

    // Example 5: Transform and collect
    let formatted: Vec<_> = sales
        .iter()
        .map(|(product, amount)| format!("{}: ${}", product, amount))
        .collect();
    
    println!("\nFormatted sales:");
    for item in formatted {
        println!("  {}", item);
    }
}
