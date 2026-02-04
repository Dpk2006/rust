// Chapter 5 Practice Exercises

#[derive(Debug, PartialEq)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    // TODO: Implement these methods
    
    // Exercise 1: Constructor
    fn new(width: u32, height: u32) -> Self {
        // your code here
        todo!()
    }
    
    // Exercise 2: Area
    fn area(&self) -> u32 {
        // your code here
        todo!()
    }
    
    // Exercise 3: Can hold
    fn can_hold(&self, other: &Rectangle) -> bool {
        // your code here
        todo!()
    }
    
    // Exercise 4: Square constructor
    fn square(size: u32) -> Self {
        // your code here
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_new() {
        let rect = Rectangle::new(30, 50);
        assert_eq!(rect.width, 30);
        assert_eq!(rect.height, 50);
    }
    
    #[test]
    fn test_area() {
        let rect = Rectangle::new(30, 50);
        assert_eq!(rect.area(), 1500);
    }
    
    #[test]
    fn test_can_hold() {
        let rect1 = Rectangle::new(30, 50);
        let rect2 = Rectangle::new(10, 40);
        let rect3 = Rectangle::new(60, 45);
        
        assert!(rect1.can_hold(&rect2));
        assert!(!rect1.can_hold(&rect3));
    }
    
    #[test]
    fn test_square() {
        let sq = Rectangle::square(20);
        assert_eq!(sq.width, 20);
        assert_eq!(sq.height, 20);
        assert_eq!(sq.area(), 400);
    }
}
