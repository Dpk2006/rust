// Dynamic Programming Demo
use dynamic_programming::{fibonacci, knapsack, lcs, coin_change};

fn main() {
    println!("=== Dynamic Programming Demo ===\n");
    
    // Fibonacci
    println!("1. Fibonacci Sequence:");
    for n in 0..=10 {
        println!("   fib({}) = {}", n, fibonacci(n));
    }
    
    // Knapsack
    println!("\n2. 0/1 Knapsack Problem:");
    let weights = vec![1, 3, 4, 5];
    let values = vec![1, 4, 5, 7];
    let capacity = 7;
    
    println!("   Weights: {:?}", weights);
    println!("   Values:  {:?}", values);
    println!("   Capacity: {}", capacity);
    
    let max_value = knapsack(&weights, &values, capacity);
    println!("   Maximum value: {}", max_value);
    
    // Longest Common Subsequence
    println!("\n3. Longest Common Subsequence:");
    let text1 = "ABCDGH";
    let text2 = "AEDFHR";
    
    println!("   Text 1: {}", text1);
    println!("   Text 2: {}", text2);
    
    let lcs_len = lcs(text1, text2);
    println!("   LCS length: {}", lcs_len);
    println!("   (LCS is 'ADH')");
    
    // Coin Change
    println!("\n4. Coin Change Problem:");
    let coins = vec![1, 2, 5];
    let amount = 11;
    
    println!("   Coins: {:?}", coins);
    println!("   Amount: {}", amount);
    
    match coin_change(&coins, amount) {
        Some(count) => println!("   Minimum coins: {}", count),
        None => println!("   Cannot make amount"),
    }
    
    println!("\n💡 DP saves computation by storing results!");
    println!("   Without DP: fib(40) takes forever");
    println!("   With DP: fib(40) is instant");
    
    println!("\n✅ DP is essential for optimization problems!");
}
