// Chapter 15 Smart Pointers Exercises

#[cfg(test)]
mod exercises {
    use std::rc::Rc;
    use std::cell::RefCell;

    // Exercise 1: Box for recursive type
    #[test]
    fn exercise_01_box() {
        // TODO: Create a binary tree using Box
        // enum Tree {
        //     Node(i32, Box<Tree>, Box<Tree>),
        //     Empty,
        // }
    }

    // Exercise 2: Rc for shared ownership
    #[test]
    fn exercise_02_rc() {
        // TODO: Create a graph node that can be referenced by multiple edges
        // Use Rc to allow multiple ownership
    }

    // Exercise 3: RefCell for interior mutability
    #[test]
    fn exercise_03_refcell() {
        let data = RefCell::new(vec![1, 2, 3]);
        
        // TODO: Mutate the vector through immutable reference
        // data.borrow_mut().push(4);
        
        // assert_eq!(*data.borrow(), vec![1, 2, 3, 4]);
    }

    // Exercise 4: Rc<RefCell<T>> combination
    #[test]
    fn exercise_04_rc_refcell() {
        // TODO: Create shared mutable data
        // let value = Rc::new(RefCell::new(5));
        // let a = Rc::clone(&value);
        // *a.borrow_mut() += 10;
        // assert_eq!(*value.borrow(), 15);
    }

    // Exercise 5: Implement Drop
    #[test]
    fn exercise_05_drop() {
        // TODO: Create a struct that prints when dropped
        // struct Logger { name: String }
        // impl Drop for Logger { ... }
    }
}
