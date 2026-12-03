use aoc_2::Color;
fn main() {
    let input = Color::load_program("list.txt").expect("failed to read file");
    let answer = Color::total_distance(&input);
    println!("The total distance is {}", answer);

    println!("The path is being rearranged for maximum distance!");
    let mut sorted = input;
    Color::sort_by_best_order(&mut sorted);
    let answer2 = Color::total_distance(&sorted);
    println!("The max distance after sorting is {}", answer2);
}
