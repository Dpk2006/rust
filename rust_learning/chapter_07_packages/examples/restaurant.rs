// Restaurant Example - Chapter 7 Demo

mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {
            println!("Added to waitlist");
        }

        pub fn seat_at_table() {
            println!("Seated at table");
        }
    }

    pub mod serving {
        pub fn take_order() {
            println!("Taking order");
        }

        pub fn serve_order() {
            println!("Serving order");
        }

        pub fn take_payment() {
            println!("Taking payment");
        }
    }
}

mod back_of_house {
    pub struct Breakfast {
        pub toast: String,
        seasonal_fruit: String,  // private
    }

    impl Breakfast {
        pub fn summer(toast: &str) -> Breakfast {
            Breakfast {
                toast: String::from(toast),
                seasonal_fruit: String::from("peaches"),
            }
        }
    }

    pub fn cook_order() {
        println!("Cooking order");
    }

    fn fix_incorrect_order() {
        cook_order();
        super::deliver_order();
    }
}

fn deliver_order() {
    println!("Delivering order");
}

pub use crate::front_of_house::hosting;

pub fn eat_at_restaurant() {
    // Absolute path
    crate::front_of_house::hosting::add_to_waitlist();

    // Relative path
    front_of_house::hosting::add_to_waitlist();

    // Using `use`
    hosting::add_to_waitlist();

    // Order breakfast
    let mut meal = back_of_house::Breakfast::summer("Rye");
    meal.toast = String::from("Wheat");
    println!("I'd like {} toast please", meal.toast);

    // Can't access seasonal_fruit (private)
    // meal.seasonal_fruit = String::from("blueberries");
}

fn main() {
    eat_at_restaurant();
}
