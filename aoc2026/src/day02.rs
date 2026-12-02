use std::error::Error;

use crate::prelude::*;

pub fn run(input: &str) -> Result<Solution, Box<dyn Error>> {
    let input = &input[..input.len() - 1];
    Ok(Solution::default().part1(part1(input)).part2(part2(input)))
}

const WAYPOINTS: &[u8] = b"roygbv";

#[must_use]
fn get_idx(c: char) -> usize {
    WAYPOINTS
        .iter()
        .position(|&cc| cc == c as u8)
        .expect("Char should be found")
}

#[must_use]
fn part1(input: &str) -> usize {
    let (mut pos, mut total) = (0, 0);
    for c in input.chars() {
        let next = get_idx(c);
        total += usize::from(next <= pos) * WAYPOINTS.len() + next - pos;
        pos = next;
    }
    total
}

#[must_use]
fn part2(input: &str) -> usize {
    // Calculate amount of movements to each waypoint
    let mut counts = [0usize; WAYPOINTS.len()];
    for c in input.chars() {
        counts[get_idx(c)] += 1;
    }
    // Initialize total sum assuming all movements are max distance
    let (mut pos, mut total) = (6, counts.iter().sum::<usize>() * WAYPOINTS.len());
    // Iterate waypoint changes backwards to consider them in the highest distance order
    for next in (1..WAYPOINTS.len()).rev().filter(|&i| counts[i] != 0) {
        // Adjust the movement distance for the change to this waypoint
        total -= pos - next;
        pos = next;
    }
    total
}
