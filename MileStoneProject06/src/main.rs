use std::io;

fn main() {
    title();

    println!();

    gather_display_information();
}

fn title() {
    println!("===========================");
    println!("RUST STUDENT GRADE ANALYZER");
    println!("===========================")
}

fn gather_display_information() -> () {
    let (first_test_score, second_test_score, third_test_score, student_name): (i32, i32, i32, String) = student_information_input_conversion();

    let total_score: i32 = total_score_calculation(first_test_score, second_test_score,third_test_score);
    let average_score: f64 = average_score_calculation(first_test_score, second_test_score, third_test_score);

    let highest_score: i32 = highest_score(first_test_score, second_test_score, third_test_score);

    let passing_status: bool = passing(average_score);

    println!("Student: {}\n", student_name);

    println!("Test Score 1: {}", first_test_score);
    println!("Test Score 2: {}", second_test_score);
    println!("Test Score 3: {}\n", third_test_score);

    println!("Combined Total: {}", total_score);
    println!("Average Score: {:.2}", average_score);
    println!("Highest Score: {}\n", highest_score);

    if passing_status == true {
        println!("Status: PASSING");
    } else {
        println!("Status: FAILING")
    }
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

    return (first_test_score, second_test_score, third_test_score, student_name);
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

fn highest_score(test_score1: i32, test_score2: i32, test_score3: i32) -> i32 {
    if test_score1 >= test_score2 && test_score1 >= test_score3 {
        test_score1
    } else if test_score2 >= test_score1 && test_score2 >= test_score3 {
        test_score2
    } else {
        test_score3
    }
}