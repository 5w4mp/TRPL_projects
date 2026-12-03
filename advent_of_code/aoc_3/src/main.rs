use std::error::Error;
use aoc_3::{count_squares, load_input};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = load_input()?;
    let total = count_squares(&input);
    println!("Squares found: {}", total);
    Ok(())
}
