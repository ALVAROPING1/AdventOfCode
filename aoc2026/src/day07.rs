use std::collections::HashMap;
use std::error::Error;

use crate::prelude::*;

pub fn run(input: &str) -> Result<Solution, Box<dyn Error>> {
    let positions = parse_input(input);
    Ok(Solution::default()
        .part1(part1(positions.clone()))
        .part2(part2(positions)))
}

#[derive(Clone, Copy, Debug)]
enum Position<'a> {
    Absolute((i32, i32)),
    Relative { to: &'a str, offset: (i32, i32) },
    Midpoint(&'a str, &'a str),
}

impl<'a> Position<'a> {
    fn new(desc: &'a str) -> Self {
        let parse = |x: &str| -> i32 { x.parse().expect("All values should be integers") };
        let parse_pair = |x: &str| {
            let (x, y) = x
                .split_once(',')
                .expect("There should be a coordinate pair");
            (parse(x), parse(y))
        };
        match desc.as_bytes()[0] {
            b'a' => Self::Absolute(parse_pair(&desc[3..])),
            b'b' => {
                let (p, q) = desc[8..]
                    .split_once(" and ")
                    .expect("There should be a point pair");
                Self::Midpoint(p, q)
            }
            _ => {
                let (offset, to) = desc
                    .split_once(" from ")
                    .expect("There should be a offset-point pair");
                let offset = parse_pair(offset);
                Self::Relative { to, offset }
            }
        }
    }
}

#[must_use]
fn parse_input(input: &str) -> HashMap<&str, Position<'_>> {
    fn parse(line: &str) -> (&str, Position<'_>) {
        let (p, desc) = line
            .split_once(" is ")
            .expect("There should be a point description");
        (p, Position::new(desc))
    }
    input.lines().map(parse).collect()
}

#[must_use]
fn solve(positions: &mut HashMap<&str, Position>, target: &str) -> Option<(i32, i32)> {
    let pos = positions.get(target).copied()?;
    Some(match pos {
        Position::Absolute(pos) => pos,
        Position::Midpoint(p, q) => {
            let p = solve(positions, p)?;
            let q = solve(positions, q)?;
            (p.0.midpoint(q.0), p.1.midpoint(q.1))
        }
        Position::Relative { to, offset } => {
            let to = solve(positions, to)?;
            (to.0 + offset.0, to.1 + offset.1)
        }
    })
}

#[must_use]
fn part1(mut positions: HashMap<&str, Position>) -> String {
    let (x, y) = solve(&mut positions, "SHOVEL").expect("SHOVEL should have a position");
    format!("{x},{y}")
}

#[must_use]
fn part2(mut positions: HashMap<&str, Position>) -> usize {
    todo!()
}
