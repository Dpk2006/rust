// OOP Demo - Trait Objects

trait Draw {
    fn draw(&self);
}

struct Button {
    width: u32,
    height: u32,
    label: String,
}

impl Draw for Button {
    fn draw(&self) {
        println!("Drawing button: {} ({}x{})", self.label, self.width, self.height);
    }
}

struct TextField {
    width: u32,
    placeholder: String,
}

impl Draw for TextField {
    fn draw(&self) {
        println!("Drawing text field: {} (width: {})", self.placeholder, self.width);
    }
}

fn main() {
    let components: Vec<Box<dyn Draw>> = vec![
        Box::new(Button {
            width: 100,
            height: 30,
            label: String::from("Submit"),
        }),
        Box::new(TextField {
            width: 200,
            placeholder: String::from("Enter name..."),
        }),
        Box::new(Button {
            width: 80,
            height: 30,
            label: String::from("Cancel"),
        }),
    ];

    println!("=== Drawing GUI Components ===\n");
    for component in components {
        component.draw();
    }
}
