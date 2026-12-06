use std::io;

fn main() {
    title();
}

fn title() {
    println!("==================");
    println!("RUST LEARNING MENU");
    println!("==================");
}

fn menu_system() {
    println!("1. Show Rust Message");
    println!("2. Show Lesson Progress");
    println!("3. Show Motivation");
    println!("4. Exit")
}

fn user_input() {
    let mut menu_choice: String = String::new();

    println!("Enter a menu choice. You only need to choose the number");

    io::stdin()
        .read_line(&mut menu_choice)
        .expect("Enter a valid input");

    if menu_choice == "1"{
        println!("This is a message in Rust");
    } else if menu_choice == "2" {
        println!("You are currently finished lesson 6");
    } else if menu_choice == "3" {
        println!("You got this!");
    } else {
        println!("Enter a valid input. Try again.");
    }
}

fn menu_loop() {
    loop {
        user_input();

        if
    }
}