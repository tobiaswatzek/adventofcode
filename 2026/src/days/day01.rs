use std::collections::HashMap;
use std::{fs, path::PathBuf};

pub fn solve(input_path: &PathBuf) -> (String, String) {
    let input = fs::read_to_string(input_path).expect("Should have been able to read the file");

    let first = solve_first(&input);
    let second = solve_second(&input);

    (first.to_string(), second.to_string())
}

fn solve_first(input: &str) -> i64 {
    let occurences = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.parse::<i64>().expect("Should have parsed"))
        .fold(HashMap::<i64, i32>::new(), |mut acc, item| {
            match acc.get(&item) {
                Some(value) => acc.insert(item, value + 1),
                None => acc.insert(item, 1),
            };
            acc
        });

    let mut sorted: Vec<(i64, i32)> = occurences
        .iter()
        .map(|pair| (*pair.0, *pair.1))
        .collect::<Vec<_>>();
    sorted.sort_by_key(|k| k.1);
    sorted
        .iter()
        .rev()
        .take(3)
        .fold(1, |acc, item| acc * item.0)
}

fn solve_second(input: &str) -> i64 {
    let occurences = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.parse::<i64>().expect("Should have parsed"))
        .fold(HashMap::<i64, i32>::new(), |mut acc, item| {
            match acc.get(&item) {
                Some(value) => acc.insert(item, value + 1),
                None => acc.insert(item, 1),
            };
            acc
        });

    let mut sorted: Vec<(i64, i32)> = occurences
        .iter()
        .map(|pair| (*pair.0, *pair.1))
        .collect::<Vec<_>>();
    sorted.sort_by_key(|k| k.1);
    sorted
        .iter()
        .take(3)
        .fold(1, |acc, item| acc * item.0)
}
