// Advanced Features Demo

fn main() {
    println!("=== Unsafe Rust ===%\n");
    
    // Raw pointers
    let mut num = 5;
    let r1 = &num as *const i32;
    
    unsafe {
        println!("r1 points to: {}", *r1);
    }
    
    println!("\n===Advanced Traits ===\n");
    
    // Type alias
    type Kilometers = i32;
    let distance: Kilometers = 100;
    println!("Distance: {distance} km");
    
    println!("\n=== Macros ===\n");
    
    // Using vec! macro
    let v = vec![1, 2, 3];
    println!("Vec from macro: {:?}", v);
}

// Custom macro
macro_rules! create_function {
    ($func_name:ident) => {
        fn $func_name() {
            println!("Function {:?} called", stringify!($func_name));
        }
    };
}

create_function!(foo);
create_function!(bar);
