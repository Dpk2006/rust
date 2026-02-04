// Two Sum Problem Example
use std::collections::HashMap;

fn two_sum(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    let mut map = HashMap::new();
    
    for (i, &num) in nums.iter().enumerate() {
        let complement = target - num;
        if let Some(&j) = map.get(&complement) {
            return Some((j, i));
        }
        map.insert(num, i);
    }
    None
}

fn main() {
    println!("=== Two Sum Problem ===\n");
    
    let nums = [2, 7, 11, 15];
    let target = 9;
    
    println!("Array: {:?}", nums);
    println!("Target: {}", target);
    
    match two_sum(&nums, target) {
        Some((i, j)) => {
            println!("\n✅ Found pair at indices {} and {}", i, j);
            println!("   nums[{}] + nums[{}] = {} + {} = {}",
                     i, j, nums[i], nums[j], nums[i] + nums[j]);
        }
        None => println!("\n❌ No pair found"),
    }
    
    // Another example
    println!("\n--- Another Example ---");
    let nums2 = [3, 2, 4];
    let target2 = 6;
    
    println!("Array: {:?}", nums2);
    println!("Target: {}", target2);
    
    match two_sum(&nums2, target2) {
        Some((i, j)) => {
            println!("\n✅ Found pair at indices {} and {}", i, j);
            println!("   nums[{}] + nums[{}] = {} + {} = {}",
                     i, j, nums2[i], nums2[j], nums2[i] + nums2[j]);
        }
        None => println!("\n❌ No pair found"),
    }
}
