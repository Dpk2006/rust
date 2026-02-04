// Maximum Subarray (Kadane's Algorithm) Example

fn max_subarray(nums: &[i32]) -> i32 {
    let mut max_so_far = nums[0];
    let mut max_ending_here = nums[0];
    
    for &num in nums.iter().skip(1) {
        max_ending_here = num.max(max_ending_here + num);
        max_so_far = max_so_far.max(max_ending_here);
    }
    
    max_so_far
}

fn main() {
    println!("=== Maximum Subarray (Kadane's Algorithm) ===\n");
    
    let arr = [-2, 1, -3, 4, -1, 2, 1, -5, 4];
    
    println!("Array: {:?}", arr);
    println!("Maximum Subarray Sum: {}", max_subarray(&arr));
    println!("(The subarray is [4, -1, 2, 1])\n");
    
    // More examples
    let examples = vec![
        (vec![1], 1),
        (vec![5, 4, -1, 7, 8], 23),
        (vec![-1, -2, -3, -4], -1),
    ];
    
    for (arr, expected) in examples {
        println!("Array: {:?}", arr);
        let result = max_subarray(&arr);
        println!("Result: {} (expected: {})", result, expected);
        println!();
    }
    
    println!("💡 Kadane's Algorithm runs in O(n) time!");
}
