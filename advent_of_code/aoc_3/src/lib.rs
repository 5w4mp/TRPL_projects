use std::fs;
use std::io;
pub fn count_squares(input: &str) -> usize {
    let grid: Vec<Vec<char>> = input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.chars().collect())
        .collect();

    let rows = grid.len();
    let cols = grid[0].len();
    let mut count = 0;

    for r1 in 0..rows {
        for c1 in 0..cols {
            if grid[r1][c1] != '#' {
                continue;
            }
            // look for top right corners in the same row
            for c2 in (c1 + 1)..cols {
                if grid[r1][c2] != '#' {
                    continue;
                }
                let side = c2 - c1;
                let r2 = r1 + side;

                // check if bottom left and bottom right are in bounds and are trees
                if r2 < rows && grid[r2][c1] == '#' && grid[r2][c2] == '#' {
                    count += 1;
                }
            }
        }
    }
    count
}
pub fn load_input() -> io::Result<String> {
    fs::read_to_string("input.txt")
}