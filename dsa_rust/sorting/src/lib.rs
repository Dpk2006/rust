//! Sorting Algorithms in Rust

/// Bubble Sort
/// Time: O(n²), Space: O(1)
pub fn bubble_sort<T: Ord>(arr: &mut [T]) {
    let n = arr.len();
    for i in 0..n {
        for j in 0..n - i - 1 {
            if arr[j] > arr[j + 1] {
                arr.swap(j, j + 1);
            }
        }
    }
}

/// Selection Sort
/// Time: O(n²), Space: O(1)
pub fn selection_sort<T: Ord>(arr: &mut [T]) {
    let n = arr.len();
    for i in 0..n {
        let mut min_idx = i;
        for j in (i + 1)..n {
            if arr[j] < arr[min_idx] {
                min_idx = j;
            }
        }
        arr.swap(i, min_idx);
    }
}

/// Merge Sort
/// Time: O(n log n), Space: O(n)
pub fn merge_sort<T: Ord + Clone>(arr: &mut [T]) {
    let n = arr.len();
    if n <= 1 {
        return;
    }
    
    let mid = n / 2;
    merge_sort(&mut arr[..mid]);
    merge_sort(&mut arr[mid..]);
    
    let mut temp = arr.to_vec();
    merge(&arr[..mid], &arr[mid..], &mut temp);
    arr.copy_from_slice(&temp);
}

fn merge<T: Ord + Clone>(left: &[T], right: &[T], result: &mut [T]) {
    let (mut i, mut j, mut k) = (0, 0, 0);
    
    while i < left.len() && j < right.len() {
        if left[i] <= right[j] {
            result[k] = left[i].clone();
            i += 1;
        } else {
            result[k] = right[j].clone();
            j += 1;
        }
        k += 1;
    }
    
    while i < left.len() {
        result[k] = left[i].clone();
        i += 1;
        k += 1;
    }
    
    while j < right.len() {
        result[k] = right[j].clone();
        j += 1;
        k += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_bubble_sort() {
        let mut arr = [5, 2, 8, 1, 9];
        bubble_sort(&mut arr);
        assert_eq!(arr, [1, 2, 5, 8, 9]);
    }
    
    #[test]
    fn test_selection_sort() {
        let mut arr = [5, 2, 8, 1, 9];
        selection_sort(&mut arr);
        assert_eq!(arr, [1, 2, 5, 8, 9]);
    }
    
    #[test]
    fn test_merge_sort() {
        let mut arr = [5, 2, 8, 1, 9];
        merge_sort(&mut arr);
        assert_eq!(arr, [1, 2, 5, 8, 9]);
    }
}
