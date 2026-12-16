use std::io;

fn main() {
    title();

    println!();

    let (first_test_score, second_test_score, third_test_score, student_name): (i32, i32, i32, String) = student_information_input_conversion();

    let total_score: i32 = total_score_calculation(first_test_score, second_test_score,third_test_score);

    println!("{}'s total score is: {}", student_name, total_score);

    let average_score: f64 = average_score_calculation(first_test_score, second_test_score, third_test_score);

    println!("{}'s average score is: {:.2}", student_name, average_score);

    let passing_status: bool = passing(average_score);
    if passing_status == true {
        let pass_status: &str = "PASSING";
        println!("{} is {}", student_name, pass_status);
    } else {
        let pass_status: &str = "FAILING";
        println!("{} is {}", student_name, pass_status)
    }
}

fn title() {
    println!("===========================");
    println!("RUST STUDENT GRADE ANALYZER");
    println!("===========================")
}

fn student_information_input_conversion() ->(i32, i32, i32, String) {
    let mut student_name: String = String::new();
    let mut first_test_score: String = String::new();
    let mut second_test_score: String = String::new();
    let mut third_test_score: String = String::new();

    println!("Enter the student's name:");
    io::stdin().read_line(&mut student_name).expect("Enter a valid input");

    let student_name: String = student_name.trim().to_string();

    println!("Enter the first test score for {}", student_name);
    io::stdin().read_line(&mut first_test_score).expect("Enter a valid input");

    println!("Enter the second test score for {}", student_name);
    io::stdin().read_line(&mut second_test_score).expect("Enter a valid input");

    println!("Enter the third test score for {}", student_name);
    io::stdin().read_line(&mut third_test_score).expect("Enter a valid input");


    let first_test_score: i32 = first_test_score.trim().parse().unwrap();
    let second_test_score: i32 = second_test_score.trim().parse().unwrap();
    let third_test_score: i32 = third_test_score.trim().parse().unwrap();

    (first_test_score, second_test_score, third_test_score, student_name)
}

fn total_score_calculation(test_score1: i32, test_score2: i32, test_score3: i32) -> i32 {
    let total_score: i32 = test_score1 + test_score2 + test_score3;

    total_score
}

fn average_score_calculation(test_score1: i32, test_score2: i32, test_score3: i32) -> f64 {
    let total_score = total_score_calculation(test_score1, test_score2, test_score3);

    let total: f64 = total_score as f64;

    let average_score: f64 = total / 3.0;

    average_score
}

fn passing(avg_score: f64) -> bool {
    if avg_score >= 70.0 {
        true
    } else {
        false
    }
}