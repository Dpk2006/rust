// Smart Pointers Demo - Linked List with Box

#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

use List::{Cons, Nil};

fn main() {
    println!("=== Box<T> - Recursive Types ===\n");
    
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    println!("Linked list: {:?}", list);
    
    println!("\n=== Rc<T> - Multiple Ownership ===\n");
    use std::rc::Rc;
    
    enum RcList {
        Cons(i32, Rc<RcList>),
        Nil,
    }
    
    use RcList::{Cons as RcCons, Nil as RcNil};
    
    let a = Rc::new(RcCons(5, Rc::new(RcCons(10, Rc::new(RcNil)))));
    println!("a strong count: {}", Rc::strong_count(&a));
    
    let _b = RcCons(3, Rc::clone(&a));
    println!("a strong count after b: {}", Rc::strong_count(&a));
    
    let _c = RcCons(4, Rc::clone(&a));
    println!("a strong count after c: {}", Rc::strong_count(&a));
    
    println!("\n=== RefCell<T> - Interior Mutability ===\n");
    use std::cell::RefCell;
    
    let data = RefCell::new(5);
    println!("Initial value: {}", data.borrow());
    
    *data.borrow_mut() = 10;
    println!("After mutation: {}", data.borrow());
}
