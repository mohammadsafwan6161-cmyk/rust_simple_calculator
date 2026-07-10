use std::io;

fn main() {
    println!("--- Welcome to My Rust Calculator ---");

    // প্রথম সংখ্যা ইনপুট নেওয়া
    println!("Enter first number:");
    let mut num1 = String::new();
    io::stdin().read_line(&mut num1).expect("Failed to read line");
    let num1: f64 = num1.trim().parse().expect("Please enter a valid number");

    // অপারেটর ইনপুট নেওয়া
    println!("Enter operator (+, -, *, /):");
    let mut operator = String::new();
    io::stdin().read_line(&mut operator).expect("Failed to read line");
    let operator = operator.trim();

    // দ্বিতীয় সংখ্যা ইনপুট নেওয়া
    println!("Enter second number:");
    let mut num2 = String::new();
    io::stdin().read_line(&mut num2).expect("Failed to read line");
    let num2: f64 = num2.trim().parse().expect("Please enter a valid number");

    // ক্যালকুলেশন
    let result = match operator {
        "+" => num1 + num2,
        "-" => num1 - num2,
        "*" => num1 * num2,
        "/" => num1 / num2,
        _ => {
            println!("Invalid operator!");
            return;
        }
    };

    println!("Result: {} {} {} = {}", num1, operator, num2, result);
}
