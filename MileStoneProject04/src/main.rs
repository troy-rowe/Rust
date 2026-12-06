use std::io;

fn main() {
    title();

    println!();

    user_input();
}

fn title() {
    println!("==================");
    println!("RUST LEARNING MENU");
    println!("==================");
}

fn menu_option() {
    println!("1. Show Rust Message");
    println!("2. Show Lesson Progress");
    println!("3. Show Motivation");
    println!("4. Exit");
}
fn user_input() {
    loop {
        menu_option();

        let mut menu_choice: String = String::new();

        println!("Enter a menu choice. You only need to choose the number");

        io::stdin()
            .read_line(&mut menu_choice)
            .expect("Enter a valid input");

        if menu_choice.trim() == "1" {
            println!("This is a message in Rust");
        }
        else if menu_choice.trim() == "2" {
            println!("You are currently finished lesson 6");
        }
        else if menu_choice.trim() == "3" {
            println!("You got this!");
        }

        if menu_choice.trim() == "4" {
            println!("Exiting program. Goodbye...");

            break
        }
    }
}