use std::io;

fn main() {
    title();

    println!();

    student_information_input_conversion();
}

fn title() {
    println!("===========================");
    println!("RUST STUDENT GRADE ANALYZER");
    println!("===========================")
}

fn student_information_input_conversion() {
    let mut student_name: String = String::new();
    let mut first_test_score: String = String::new();
    let mut second_test_score: String = String::new();
    let mut third_test_score: String = String::new();

    println!("Enter the student's name:");
    io::stdin().read_line(&mut student_name).expect("Enter a valid input");

    let student_name: &str = student_name.trim();

    println!("Enter the first test score for {}", student_name);
    io::stdin().read_line(&mut first_test_score).expect("Enter a valid input");

    println!("Enter the second test score for {}", student_name);
    io::stdin().read_line(&mut second_test_score).expect("Enter a valid input");

    println!("Enter the third test score for {}", student_name);
    io::stdin().read_line(&mut third_test_score).expect("Enter a valid input");
}