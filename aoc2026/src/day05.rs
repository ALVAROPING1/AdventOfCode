use std::error::Error;

use crate::prelude::*;

pub fn run(input: &str) -> Result<Solution, Box<dyn Error>> {
    let buttons: Vec<_> = input.split(' ').map(Button::new).collect();
    Ok(Solution::default()
        .part1(part1(&buttons))
        .part2(part2(&buttons)))
}

#[derive(Clone, Copy, Debug)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
}

impl Button {
    fn new(button: &str) -> Self {
        let button = &button.as_bytes()[1..button.len() - 1];
        let digit = |x| (x - b'0') as usize;
        match button[0] {
            b'*' => Self::Multiply(digit(button[1])),
            b'/' => Self::Divide(digit(button[1])),
            b'o' => Self::Octal,
            b'b' => Self::Divide(10),
            num if button.len() > 1 => Self::Replace(digit(num), digit(button[3])),
            num => Self::Append(digit(num)),
        }
    }

    fn apply(&self, state: usize) -> usize {
        fn change_base(mut x: usize, base: usize, replace: impl Fn(usize) -> usize) -> usize {
            let (mut acc, mut mult) = (0, 1);
            loop {
                acc += replace(x % base) * mult;
                mult *= 10;
                x /= base;
                if x == 0 {
                    break acc;
                }
            }
        }

        match *self {
            Self::Append(x) => state * 10 + x,
            Self::Multiply(x) => state * x,
            Self::Divide(x) => state / x,
            Self::Replace(a, b) => change_base(state, 10, |d| if d == a { b } else { d }),
            Self::Octal => change_base(state, 8, |d| d),
        }
    }
}

#[must_use]
fn solve(buttons: &[Button], depth: usize) -> usize {
    let (mut seen, mut total) = (vec![false; 10000], 0);
    let mut mark = |state| match &mut seen[state] {
        true => false,
        seen => {
            *seen = true;
            total += state;
            true
        }
    };
    let mut queue = std::collections::VecDeque::from([(0, 0)]);
    while let Some((state, presses)) = queue.pop_front() {
        if mark(state) && presses < depth {
            for button in buttons {
                let next = button.apply(state);
                if next < 10000 {
                    queue.push_back((next, presses + 1));
                }
            }
        }
    }
    total
}

#[must_use]
fn part1(buttons: &[Button]) -> usize {
    solve(buttons, 3)
}

#[must_use]
fn part2(buttons: &[Button]) -> usize {
    solve(buttons, usize::MAX)
}
