use std::io;

fn main() {
    title();

    println!();

    personal_info();

    println!();

    learning_progress();

    println!();

    data_types();

    println!();

    mutable_var();

    println!();

    menu_loop();
}

fn title() {
    println!("======================");
    println!("RUST STUDENT DASHBOARD");
    println!("======================");
}

fn personal_info() {
    let name: &str = "Troy";
    let age: i32 = 24;
    let major: &str = "Computer Science";
    let fav_programming_lang: &str = "Rust";

    println!("My name is {} and I am {} years old. My major is {} and my favorite programming language is {}", name, age, major, fav_programming_lang)
}

fn data_types() {
    let integer: i32 = 3;
    let float: f64 = 3.14;
    let boolean: bool = true;
    let character: char = 'B';
    let string: &str = "Hello";

    println!("This is an example of an i32: {}", integer);
    println!("This is an example of an f64: {}", float);
    println!("This is an example of a bool: {}", boolean);
    println!("This is an example of a char: {}", character);
    println!("This is an example of &str: {}", string);
}

fn mutable_var() {
    let mut var1: i32 = 45;
    let mut var2: f64 = 6.7;

    println!("{}", var1);
    println!("{}", var2);

    var1 = 5;
    var2 = 2.1;

    println!("{}", var1);
    println!("{}", var2);
}

fn learning_progress() {
    let current_rust_lesson: i32 = 6;
    let hours_studied: f64 = 2.0;
    let current_goal: &str = "Learn systems engineering";

    println!("My current lesson in Rust is {} and I have studied for {} hours. My learning goal is {}", current_rust_lesson, hours_studied, current_goal)
}

fn menu_system_options() {
    println!("1. View Personal Information");
    println!("2. View Learning Progress");
    println!("3. View Secret Message");
    println!("4. Exit\n")
}

fn menu_loop() {
    loop {
        let mut user_input: String = String::new();

        println!("Please select a number below: ");

        menu_system_options();

        io::stdin()
            .read_line(&mut user_input)
            .expect("Enter a valid input");

        if user_input.trim() == "1"{
            let mut user_info_name: String = String::new();
            let mut user_info_age: String = String::new();
            let mut user_info_lang: String = String::new();

            println!("\nEnter your information below:\n");

            println!("What is your name?");
            io::stdin().read_line(&mut user_info_name).expect("Enter a valid input"); //I am keeping this together for readability

            println!("\nHow old are you?");
            io::stdin().read_line(&mut user_info_age).expect("Enter a valid input");

            println!("\nWhat language are you learning?");
            io::stdin().read_line(&mut user_info_lang).expect("Enter a valid input");

            println!("\nHello, {}. You are {} years old and you are learning {}\n", user_info_name.trim(), user_info_age.trim(), user_info_lang.trim());
        }
        else if user_input.trim() == "2" {
            let mut lesson_num: String = String::new();

            println!("\nWhat lesson are you on?");
            io::stdin().read_line(&mut lesson_num).expect("Enter a valid input");

            println!("\nYou are on Lesson {}\n", lesson_num.trim());
        }
        else if user_input.trim() == "3" {
            loop {
                let mut secret_number: String = String::new();

                println!("\nEnter the secret number");
                io::stdin().read_line(&mut secret_number).expect("Invalid input");

                if secret_number.trim() != "1234" {
                    println!("\nWrong number. Try again");
                }
                else {
                    println!("\nThat is correct!\n");
                    break
                }
            }
        }
        else if user_input.trim() == "4" {
            println!("Exiting program...");
            break
        }
        else {
            println!("Invalid input. Try again")
        }
    }
}