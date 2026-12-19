use std::io;

fn main() {
    gather_display_info()
}

fn gather_display_info() -> () {
    let (name, monthly_income, monthly_housing, monthly_transport, monthly_food, monthly_misc) = user_input();
    println!("Name: {}", name);
    println!("{}'s monthly income: ${}", name, monthly_income);
    println!("{}'s monthly housing: ${}", name, monthly_housing);
    println!("{}'s monthly transportation: ${}", name, monthly_transport);
    println!("{}'s monthly food: ${}", name, monthly_food);
    println!("{}'s monthly miscellaneous: ${}", name, monthly_misc);
}

fn user_input() -> (String, f64, f64, f64, f64, f64) {
    let mut name: String = String::new();
    let mut monthly_income: String = String::new();
    let mut monthly_housing: String = String::new();
    let mut monthly_transportation: String = String::new();
    let mut monthly_food: String = String::new();
    let mut monthly_misc: String = String::new();

    println!("Enter the user's name:");
    io::stdin().read_line(&mut name).expect("Invalid input");

    let name: String = name.trim().to_string();

    println!("Enter {name}'s monthly income:");
    io::stdin().read_line(&mut monthly_income).expect("Invalid input");

    println!("Enter {name}'s housing expenses:");
    io::stdin().read_line(&mut monthly_housing).expect("Invalid input");

    println!("Enter {name}'s transportation expenses:");
    io::stdin().read_line(&mut monthly_transportation).expect("Invalid input");

    println!("Enter {name}'s food expenses:");
    io::stdin().read_line(&mut monthly_food).expect("Invalid input");

    println!("Enter {name}'s miscellaneous expenses:");
    io::stdin().read_line(&mut monthly_misc).expect("Invalid input");

    let monthly_income: f64 = monthly_income.trim().parse().unwrap();
    let monthly_housing: f64 = monthly_housing.trim().parse().unwrap();
    let monthly_transportation: f64 = monthly_transportation.trim().parse().unwrap();
    let monthly_food: f64 = monthly_food.trim().parse().unwrap();
    let monthly_misc: f64 = monthly_misc.trim().parse().unwrap();

    (name, monthly_income, monthly_housing, monthly_transportation, monthly_food, monthly_misc)
}