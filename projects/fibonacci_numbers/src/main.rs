use std::io;


fn main() {
    
    let mut num = String::new();
    println!("Please enter a number to put into the fibonacci formula.");
    io::stdin().read_line(&mut num).expect("Failed to read line.");
    let num: u32 = num.trim().parse().expect("Please input a number.");
    let result = fib(num);
    println!("The Fibonacci number is: {result}");

}
// Fibonacci Numbers
// Base case: F(0) = 0
// Base case: F(1) = 1
// Fib = F(n-1) + F(n-2)n fibonacci numbers
fn fib(n: u32) -> u32 {
    if n == 0 {
        0
    }
    else if n == 1 {
        1
    }
    else {
        fib(n - 1) + fib(n-2)
    }
}