use itertools::Itertools;
use std::error::Error;

use crate::prelude::*;

pub fn run(input: &str) -> Result<Solution, Box<dyn Error>> {
    let ids = process_lines(input);
    Ok(Solution::default().part1(part1(&ids)).part2(part2(&ids)))
}

fn process_lines(input: &str) -> Vec<u16> {
    input
        .split_terminator('\n')
        .map(|line| line.parse().expect("All values should be integers"))
        .collect()
}

#[must_use]
fn solve<T: Ord>(ids: &[u16], ord: impl Fn(usize) -> T) -> usize {
    ids.iter()
        .counts()
        .into_iter()
        .k_largest_by_key(3, |(_, counts)| ord(*counts))
        .map(|(x, _)| *x as usize)
        .product()
}

#[must_use]
fn part1(ids: &[u16]) -> usize {
    solve(ids, |x| x)
}

#[must_use]
fn part2(ids: &[u16]) -> usize {
    solve(ids, std::cmp::Reverse)
}
