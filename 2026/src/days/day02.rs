use std::collections::HashMap;
use std::{fs, path::PathBuf};

pub fn solve(input_path: &PathBuf) -> (String, String) {
    let input = fs::read_to_string(input_path).expect("Should have been able to read the file");

    let first = solve_first(&input);
    let second = solve_second(&input);

    (first.to_string(), second.to_string())
}

fn solve_first(input: &str) -> usize {
    let waypoints = ['r','o', 'y', 'g', 'b','v'];
     let waypoints_len = waypoints.len();
    let mut position = 0;

    for destination in input.chars() {
        let mut standing = true;
        while standing || waypoints[position % waypoints_len] != destination {
            position += 1;
            standing = false;
        }
    }

    position
}

fn solve_second(input: &str) -> i64 {
    0
}
