use std::error::Error;

use crate::prelude::*;

pub fn run(input: &str) -> Result<Solution, Box<dyn Error>> {
    let (seed, start, size) = parse_input(input);
    Ok(Solution::default()
        .part1(part1(seed, start - 1, size))
        .part2(part2(seed, start - 1, size)))
}

#[must_use]
fn parse_input(input: &str) -> (&str, usize, usize) {
    let mut lines = input.lines();
    let mut next_line = || lines.next().expect("There should be another line");
    let parse = |x: &str| -> usize { x.parse().expect("All values should be integers") };
    let seed = next_line().trim_prefix("Seed: ");
    let start = parse(next_line().trim_prefix("Password start: "));
    let size = parse(next_line().trim_prefix("Password length: "));
    (seed, start, size)
}

#[must_use]
fn solve(seed: &str, start: usize, size: usize) -> String {
    (start..start + size).map(|i| get_char(seed, i)).collect()
}

#[must_use]
const fn offset(seed: &str, n: usize) -> usize {
    seed.len() + n * (n - 1) / 2
}

#[must_use]
fn get_char(seed: &str, pos: usize) -> char {
    if pos < seed.len() {
        seed.as_bytes()[pos] as char
    } else {
        let (n, i) = (1..)
            .find_map(|n| {
                let j = offset(seed, n);
                (j <= pos && pos < j + n).then_some((n, pos - j))
            })
            .expect("There should be a value that satisfies the condition");
        get_char(seed, n - 2 + n - i)
    }
}

#[must_use]
fn part1(seed: &str, start: usize, size: usize) -> String {
    solve(seed, start, size)
}

#[must_use]
fn part2(seed: &str, start: usize, size: usize) -> String {
    solve(seed, start + 100_000_000_000_000, size)
}
