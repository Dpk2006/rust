// Advanced Collections Exercises
use std::collections::HashMap;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vector_capacity() {
        let mut v: Vec<i32> = Vec::with_capacity(10);
        assert_eq!(v.len(), 0);
        assert_eq!(v.capacity(), 10);
        
        for i in 0..10 { v.push(i); }
        
        assert_eq!(v.len(), 10);
        // Capacity should still be 10 (no realloc)
        assert_eq!(v.capacity(), 10);
        
        v.push(11);
        // Now it reallocated!
        assert!(v.capacity() > 10);
    }

    #[test]
    fn test_hashmap_entry_api() {
        let text = "hello world hello";
        let mut map = HashMap::new();
        
        for word in text.split_whitespace() {
            // TODO: Use entry().or_insert() to count words
            let count = map.entry(word).or_insert(0);
            *count += 1;
        }
        
        assert_eq!(map["hello"], 2);
        assert_eq!(map["world"], 1);
    }
    
    #[test]
    fn test_utf8_slicing() {
        let s = "नमस्ते"; // "Namaste" in Hindi
        // This is 18 bytes (3 bytes per char * 6 chars? No, let's allow rust to tell us)
        
        // TODO: Get the first character "न"
        // Hint: You can't index range [0..1]. You need [0..3] probably.
        // Try to find the byte indices using .char_indices()
        
        let mut chars = s.chars();
        assert_eq!(chars.next(), Some('न'));
    }
}
