# Lesson 7: Basic Array Algorithms

## 🎯 Linear Search
Now that we know loops and arrays, let's write our first real algorithm.

**Problem:** Find if a number exists in an array.

```rust
fn main() {
    let numbers = [10, 20, 30, 40, 50];
    let target = 30;
    let mut found = false;

    for &num in numbers.iter() {
        if num == target {
            found = true;
            break; // Stop looking once found!
        }
    }

    if found {
        println!("Found it!");
    } else {
        println!("Not found.");
    }
}
```

## 🔄 Reversing an Array
To reverse an array without creating a new one (in-place), we swap elements from ends moving inward.

```rust
fn main() {
    let mut arr = [1, 2, 3, 4, 5];
    let len = arr.len();
    
    // Loop only halfway
    for i in 0..len / 2 {
        let temp = arr[i];
        arr[i] = arr[len - 1 - i];
        arr[len - 1 - i] = temp;
    }
    
    println!("Reversed: {:?}", arr);
}
```

**DSA Connection:**
- Linear Search is **O(n)**.
- Reversing is **O(n)** time, **O(1)** space (no new array created).
