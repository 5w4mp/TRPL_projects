use aoc_3::count_squares;
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_maps_square_counts() {
        let cases: &[(&str, usize)] = &[
            // 1 square each
            (
                "\
#...#
.....
.....
.....
#...#",
                1,
            ),
            (
                "\
.#..#
.....
.....
.#..#
.....",
                1,
            ),
            (
                "\
.....
.....
.##..
.##..
.....",
                1,
            ),
            (
                "\
#.###
.##.#
##.##
.#.#.
.##.#",
                1,
            ),
            // 2 squares each
            (
                "\
#..#
.##.
.##.
#..#",
                2,
            ),
            (
                "\
#...#
.....
..#.#
.....
#.#.#",
                2,
            ),
            (
                "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
                2,
            ),
            (
                "\
.##..
.##.#
.....
#.##.
..##.",
                2,
            ),
            // 5 squares
            (
                "\
#.#.#
.....
#.#.#
.....
#.#.#",
                5,
            ),
            // 30 squares
            (
                "\
#####
#####
#####
#####
#####",
                30,
            ),
        ];

        for (i, (map, expected)) in cases.iter().enumerate() {
            let actual = count_squares(map);
            assert_eq!(
                actual, *expected,
                "case {} failed: got {}, expected {}",
                i, actual, expected
            );
        }
    }
}