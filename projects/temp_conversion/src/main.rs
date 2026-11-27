use std::io;
use std::env;
fn main() {
    // collect command line args into a vector
    let args: Vec<String> = env::args().collect();

    // ensure the user actually passed an argument
    if args.len() < 2 {
        println!("Please provide a mode: 'f2c' or 'c2f'");
        return;
    }
    // read the argument at index 1
    let mode = &args[1];

    // Set up the input string 
    let mut num = String::new();
    println!("Please enter a number to convert.");
    io::stdin().read_line(&mut num).expect("Failed to read line.");

    // Convert the string input into f64 so my functions
    // can use it.
    let num: f64 = num.trim().parse().expect("Please type a valid number.");

    // control flow using match
    match mode.as_str() {
        "f2c" => {
            let result = farenheit_to_celsius(num);
            println!("Result: {} Celsius", result);
        }
        "c2f" => {
            let result = celsius_to_farenheit(num);
            println!("Result: {} Farenheit", result);
        }
        _ => {
            println!("Unknown mode.  Use 'f2c' or 'c2f'.");
        }
    }

}


fn farenheit_to_celsius(number: f64) -> f64{
    let formula = (number - 32.0) * (5.0/9.0);
    return formula

}
fn celsius_to_farenheit(number: f64) -> f64{
    let formula = (number * (9.0/5.0)) + 32.0;
    return formula;
}