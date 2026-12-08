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

// Finds the character that should be in the given position of the final string
#[must_use]
fn get_char(seed: &str, pos: usize) -> char {
    if pos < seed.len() {
        // Base case: the position is within the seed, so just index and get the character
        seed.as_bytes()[pos] as char
    } else {
        // Recursive case: the position is outside of the seed, so calculate the position from which
        // this index was copied and get its character.
        //
        // On the step n+1, n+1 characters get added to the string, read from the indices
        // [n, n + n+1) = [n, 2n+1). Since the string is reversed, we start reading from the end of
        // the range and thus the character written at offset i within this step is read from index
        // 2n+1 - 1 - i = 2n-i. Thus, we need to know the step n and offset i at which the character
        // is written
        //
        // After n steps, 1 + 2 + ... + n = triangle(n) = n(n+1) / 2 characters have been
        // added. Thus, characters added during the step n+1 get written to
        // len(seed) + triangle(n) + offset, so we need to find the max n such that
        // len(seed) + triangle(n) <= pos. We can do that by setting them equal and solving for n,
        // rounding down and using the positive root
        let n = ((1 + 4 * 2 * (pos - seed.len())).isqrt() - 1) / 2;
        let offset = pos - (seed.len() + n * (n + 1) / 2);
        get_char(seed, 2 * n - offset)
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
