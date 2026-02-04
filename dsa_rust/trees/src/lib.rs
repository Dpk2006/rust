//! Binary Search Tree Implementation

use std::cmp::Ordering;

#[derive(Debug)]
pub struct BST<T> {
    root: Option<Box<Node<T>>>,
}

#[derive(Debug)]
struct Node<T> {
    value: T,
    left: Option<Box<Node<T>>>,
    right: Option<Box<Node<T>>>,
}

impl<T: Ord> BST<T> {
    pub fn new() -> Self {
        BST { root: None }
    }
    
    pub fn insert(&mut self, value: T) {
        self.root = Self::insert_rec(self.root.take(), value);
    }
    
    fn insert_rec(node: Option<Box<Node<T>>>, value: T) -> Option<Box<Node<T>>> {
        match node {
            None => Some(Box::new(Node {
                value,
                left: None,
                right: None,
            })),
            Some(mut n) => {
                match value.cmp(&n.value) {
                    Ordering::Less => n.left = Self::insert_rec(n.left, value),
                    Ordering::Greater => n.right = Self::insert_rec(n.right, value),
                    Ordering::Equal => {}
                }
                Some(n)
            }
        }
    }
    
    pub fn search(&self, value: &T) -> bool {
        Self::search_rec(&self.root, value)
    }
    
    fn search_rec(node: &Option<Box<Node<T>>>, value: &T) -> bool {
        match node {
            None => false,
            Some(n) => match value.cmp(&n.value) {
                Ordering::Equal => true,
                Ordering::Less => Self::search_rec(&n.left, value),
                Ordering::Greater => Self::search_rec(&n.right, value),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_insert_and_search() {
        let mut bst = BST::new();
        bst.insert(5);
        bst.insert(3);
        bst.insert(7);
        
        assert!(bst.search(&5));
        assert!(bst.search(&3));
        assert!(bst.search(&7));
        assert!(!bst.search(&10));
    }
}
