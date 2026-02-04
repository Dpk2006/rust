# Lesson 1: Writing Tests

## 🧪 The `#[test]` Attribute
Rust has first-class testing execution.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(2 + 2, 4);
    }

    #[test]
    fn test_vector_sort() {
        let mut v = vec![3, 1, 2];
        v.sort();
        assert_eq!(v, vec![1, 2, 3]);
    }
}
```

## 🎯 Testing Algorithms
Algorithms are tricky. They have **edge cases**.
When you write a sorting algorithm, you MUST test:
1. Average case: `[3, 1, 2]`
2. Empty array: `[]`
3. Single element: `[1]`
4. Already sorted: `[1, 2, 3]`
5. Reverse sorted: `[3, 2, 1]`
6. Duplicates: `[1, 2, 1]`

Automated testing ensures your logic handles all these cases.

## 🚀 Running Tests
```bash
cargo test
```
