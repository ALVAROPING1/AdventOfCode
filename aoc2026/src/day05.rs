use std::collections::{HashSet, VecDeque};
use std::error::Error;

use crate::prelude::*;

pub fn run(input: &str) -> Result<Solution, Box<dyn Error>> {
    let buttons = parse_buttons(input);
    Ok(Solution::default()
        .part1(part1(&buttons))
        .part2(part2(&buttons)))
}

#[derive(Clone, Copy, Debug)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

impl Button {
    fn new(button: &str) -> Self {
        let button = &button.as_bytes()[1..button.len() - 1];
        match button[0] {
            b'*' => Self::Multiply(button[1] - b'0'),
            b'/' => Self::Divide(button[1] - b'0'),
            b'o' => Self::Octal,
            b'b' => Self::Backspace,
            num if button.len() > 1 => Self::Replace(num, button[3]),
            num => Self::Append(num - b'0'),
        }
    }

    fn apply(self, state: usize) -> usize {
        match self {
            Self::Append(x) => state * 10 + x as usize,
            Self::Multiply(x) => state * x as usize,
            Self::Divide(x) => state / x as usize,
            Self::Replace(a, b) => state
                .to_string()
                .chars()
                .map(|x| if x == a as char { b as char } else { x })
                .collect::<String>()
                .parse()
                .expect("There shouldn't be parse errors"),
            Self::Octal => format!("{state:o}")
                .parse()
                .expect("There shouldn't be parse errors"),
            Self::Backspace => state / 10,
        }
    }
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input.split(' ').map(Button::new).collect()
}

#[must_use]
fn solve(buttons: &[Button], depth: usize) -> usize {
    let mut seen = HashSet::new();
    let mut queue = VecDeque::from([(0, 0)]);
    while let Some((state, presses)) = queue.pop_front() {
        if seen.insert(state) && presses < depth {
            for button in buttons {
                let next = button.apply(state);
                if next < 10000 {
                    queue.push_back((next, presses + 1));
                }
            }
        }
    }
    seen.iter().sum()
}

#[must_use]
fn part1(buttons: &[Button]) -> usize {
    solve(buttons, 3)
}

#[must_use]
fn part2(buttons: &[Button]) -> usize {
    solve(buttons, usize::MAX)
}
