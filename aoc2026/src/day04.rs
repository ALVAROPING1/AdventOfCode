use std::error::Error;

use crate::prelude::*;

pub fn run(input: &str) -> Result<Solution, Box<dyn Error>> {
    Ok(Solution::default().part1(part1(input)).part2(part2(input)))
}

// Calculates the minimum program length using a brute-force search
#[must_use]
fn solve_barcode(barcode: &str) -> usize {
    // For each possible program length
    'len: for len in 1.. {
        // For each instruction within the program
        for offset in 0..len {
            // Check that all positions on the barcode that will be set by this instruction can be
            // set to the same color
            let mut instruction = barcode.as_bytes()[offset];
            for i in ((offset + len)..barcode.len()).step_by(len) {
                let curr = barcode.as_bytes()[i];
                if instruction != curr && curr != b'?' && instruction != b'?' {
                    // If there is a mismatch, a program with this length can't replicate the barcode
                    continue 'len;
                }
                instruction = curr;
            }
        }
        return len; // If there were no mismatches, we found a solution with the currently tested length
    }
    unreachable!();
}

#[must_use]
fn part1(input: &str) -> usize {
    input.lines().map(solve_barcode).sum()
}

#[must_use]
fn part2(input: &str) -> usize {
    let input: String = input.chars().filter(|c| *c != '\n').collect();
    solve_barcode(&input)
}
