use std::error::Error;

use crate::prelude::*;

pub fn run(input: &str) -> Result<Solution, Box<dyn Error>> {
    let (part1, part2) = solve(parse_input(input));
    Ok(Solution::default().part1(part1).part2(part2))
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

fn parse_input(input: &str) -> impl Iterator<Item = (&str, Position<'_>)> {
    fn parse(line: &str) -> (&str, Position<'_>) {
        let (p, desc) = line
            .split_once(" is ")
            .expect("There should be a point description");
        (p, Position::new(desc))
    }
    input.lines().map(parse)
}

fn solve<'a>(positions: impl Iterator<Item = (&'a str, Position<'a>)> + 'a) -> (String, String) {
    use z3::ast::Real;
    // This is a complex system of equations (calculating coordinates might require combining
    // multiple different coordinate definitions in arbitrary ways), so give the equations
    // to a system of equations solver. Some of the coordinates might not be integers, so we need to
    // use real variables

    let solver = z3::Solver::new();
    let var = |name, i| Real::new_const(format!("{name}_{i}"));
    let real = |x: i32| Real::from_rational(x.into(), 1);
    for (p, def) in positions {
        match def {
            Position::Absolute((x, y)) => {
                solver.assert(var(p, 0).eq(real(x)));
                solver.assert(var(p, 1).eq(real(y)));
            }
            Position::Relative { to, offset } => {
                solver.assert(var(p, 0).eq(var(to, 0) + real(offset.0)));
                solver.assert(var(p, 1).eq(var(to, 1) + real(offset.1)));
            }
            Position::Midpoint(a, b) => {
                solver.assert(var(p, 0).eq((var(a, 0) + var(b, 0)) / real(2)));
                solver.assert(var(p, 1).eq((var(a, 1) + var(b, 1)) / real(2)));
            }
        }
    }

    assert_eq!(solver.check(), z3::SatResult::Sat);
    let model = solver
        .get_model()
        .expect("We already checked that there is a solution");
    let eval = |var: &Real| {
        model
            .eval(var, false)
            .expect("The variable evaluation shouldn't fail")
            .as_rational()
            .expect("There should be a result")
            .0
    };
    let get_pos = |x, y| format!("{},{}", eval(&x), eval(&y));
    (
        get_pos(var("SHOVEL", 0), var("SHOVEL", 1)),
        get_pos(var("X", 0), var("X", 1)),
    )
}
