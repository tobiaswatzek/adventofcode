use std::{fs, path::PathBuf};

pub fn solve(input_path: &PathBuf) -> (String, String) {
    let input = fs::read_to_string(input_path).expect("Should have been able to read the file");

    let first = solve_first(&input);
    let second = solve_second(&input);

    (first.to_string(), second.to_string())
}

fn solve_first(input: &str) -> usize {
    let grid = input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.chars().map(|c| c == '#').collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut square_count = 0;

    for (y, row) in grid.iter().enumerate() {
        for (x, &position) in row.iter().enumerate() {
            if !position {
                continue;
            }

            square_count += check_for_square(x, y, &grid);
        }
    }

    square_count
}

fn check_for_square(pos_x: usize, pos_y: usize, grid: &Vec<Vec<bool>>) -> usize {
    let mut square_count = 0;
    let mut x = pos_x;
    let mut y = pos_y;
    while x + 1 < grid[pos_y].len() && y + 1 < grid.len() {
        let down = grid[y + 1][pos_x];
        let right = grid[pos_y][x + 1];
        let lower_right = grid[y + 1][x + 1];

        if down && right && lower_right {
            square_count += 1;
        }
        x += 1;
        y += 1;
    }

    square_count
}

fn solve_second(_input: &str) -> i64 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solve_first_works() {
        let cases = vec![
            (
                "#...#
.....
.....
.....
#...#",
                1,
            ),
            (
                ".#..#
.....
.....
.#..#
.....",
                1,
            ),
            (
                ".....
.....
.##..
.##..
.....",
                1,
            ),
            (
                "#.###
.##.#
##.##
.#.#.
.##.#",
                1,
            ),
            (
                "#..#
.##.
.##.
#..#",
                2,
            ),
            (
                "#...#
.....
..#.#
.....
#.#.#",
                2,
            ),
            (
                "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
                2,
            ),
            (
                ".##..
.##.#
.....
#.##.
..##.",
                2,
            ),
            (
                "#.#.#
.....
#.#.#
.....
#.#.#",
                5,
            ),
            (
                "#####
#####
#####
#####
#####",
                30,
            ),
        ];

        for case in cases {
            let result = solve_first(&case.0);
            assert_eq!(result, case.1, "Case {}", case.0);
        }
    }
}
