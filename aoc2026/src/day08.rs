use std::error::Error;

use crate::prelude::*;

pub fn run(input: &str) -> Result<Solution, Box<dyn Error>> {
    let mut lines = input.lines();
    let mut next_line = || lines.next().expect("There should be another line");
    let parse = |x: &str| -> usize { x.parse().expect("All values should be integers") };
    let seed = next_line().trim_prefix("Seed: ");
    let start = parse(next_line().trim_prefix("Password start: "));
    let size = parse(next_line().trim_prefix("Password length: "));
    Ok(Solution::default().part1(part1(seed, start - 1, size)))
    // .part2(part2(&buttons)))
}

#[must_use]
fn part1(seed: &str, start: usize, size: usize) -> String {
    let end = start + size;
    let mut buf = seed.to_string();
    buf.reserve(end - buf.len());
    for n in 1.. {
        if buf.len() >= end {
            break;
        }
        for i in (n - 1..n - 1 + n).rev() {
            buf.push(buf.as_bytes()[i] as char);
        }
    }
    buf[start..end].to_string()
}

// #[must_use]
// fn part2(buttons: &[Button]) -> usize {
//     todo!()
// }
