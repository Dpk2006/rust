//! Linear Search
//! 
//! Time Complexity: O(n)
//! Space Complexity: O(1)

pub fn linear_search<T: PartialEq>(arr: &[T], target: &T) -> Option<usize> {
    for (index, item) in arr.iter().enumerate() {
        if item == target {
            return Some(index);
        }
    }
    None
}

//! Binary Search
//! 
//! Time Complexity: O(log n)
//! Space Complexity: O(1)
//! 
//! Requires: Sorted array

pub fn binary_search<T: Ord>(arr: &[T], target: &T) -> Option<usize> {
    let mut left = 0;
    let mut right = arr.len();
    
    while left < right {
        let mid = left + (right - left) / 2;
        match arr[mid].cmp(target) {
            std::cmp::Ordering::Equal => return Some(mid),
            std::cmp::Ordering::Less => left = mid + 1,
            std::cmp::Ordering::Greater => right = mid,
        }
    }
    None
}

//! Find Maximum Element
pub fn find_max<T: Ord + Copy>(arr: &[T]) -> Option<T> {
    arr.iter().max().copied()
}

//! Reverse Array In-Place
pub fn reverse<T>(arr: &mut [T]) {
    let mut left = 0;
    let mut right = arr.len().saturating_sub(1);
    
    while left < right {
        arr.swap(left, right);
        left += 1;
        right = right.saturating_sub(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_linear_search() {
        let arr = [1, 3, 5, 7, 9];
        assert_eq!(linear_search(&arr, &5), Some(2));
        assert_eq!(linear_search(&arr, &10), None);
    }
    
    #[test]
    fn test_binary_search() {
        let arr = [1, 3, 5, 7, 9, 11, 13];
        assert_eq!(binary_search(&arr, &7), Some(3));
        assert_eq!(binary_search(&arr, &10), None);
    }
    
    #[test]
    fn test_find_max() {
        let arr = [1, 5, 3, 9, 2];
        assert_eq!(find_max(&arr), Some(9));
    }
    
    #[test]
    fn test_reverse() {
        let mut arr = [1, 2, 3, 4, 5];
        reverse(&mut arr);
        assert_eq!(arr, [5, 4, 3, 2, 1]);
    }
}
