// Chapter 6 Practice Exercises

#[derive(Debug, PartialEq)]
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

// TODO: Implement these functions

// Exercise 1: Value in cents
fn value_in_cents(coin: Coin) -> u8 {
    // Use match to return the value
    todo!()
}

// Exercise 2: Plus one (Option)
fn plus_one(x: Option<i32>) -> Option<i32> {
    // Add 1 if Some, return None if None
    todo!()
}

// Exercise 3: Safe division
fn divide(a: i32, b: i32) -> Option<i32> {
    // Return Some(a/b) if b != 0, None otherwise
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_value_in_cents() {
        assert_eq!(value_in_cents(Coin::Penny), 1);
        assert_eq!(value_in_cents(Coin::Nickel), 5);
        assert_eq!(value_in_cents(Coin::Dime), 10);
        assert_eq!(value_in_cents(Coin::Quarter), 25);
    }
    
    #[test]
    fn test_plus_one() {
        assert_eq!(plus_one(Some(5)), Some(6));
        assert_eq!(plus_one(None), None);
    }
    
    #[test]
    fn test_divide() {
        assert_eq!(divide(10, 2), Some(5));
        assert_eq!(divide(10, 0), None);
    }
}
