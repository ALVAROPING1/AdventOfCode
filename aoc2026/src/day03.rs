use std::error::Error;

use crate::prelude::*;
use utils_rust::parse::Str2D;

pub fn run(input: &str) -> Result<Solution, Box<dyn Error>> {
    let map = Str2D::new(input);
    Ok(Solution::default().part1(part1(&map)).part2(part2(&map)))
}

fn for_each_tree(map: &Str2D, (sx, sy): (usize, usize), mut f: impl FnMut(usize, usize)) {
    for y in sy..map.rows() {
        for x in sx..map.cols() {
            if map.char(&(x, y)) != '#' {
                continue;
            }
            f(x, y);
        }
    }
}

#[must_use]
fn all_trees(map: &Str2D, pos: &[(usize, usize)]) -> bool {
    pos.iter().copied().all(|(x, y)| map.char(&(x, y)) == '#')
}

#[must_use]
fn part1(map: &Str2D) -> usize {
    let mut total = 0;
    for_each_tree(map, (0, 0), |x, y| {
        let iters = std::cmp::min(map.rows() - y, map.cols() - x);
        for offset in 1..iters {
            let pos = [(x + offset, y + offset), (x, y + offset), (x + offset, y)];
            total += usize::from(all_trees(map, &pos));
        }
    });
    total
}

#[must_use]
fn part2(map: &Str2D) -> usize {
    let mut total = 0;
    for_each_tree(map, (0, 0), |x, y| {
        for_each_tree(map, (x + 1, y), |nx, ny| {
            let offset = (nx - x, ny - y);
            let rot = |x: usize, y: usize| (x.overflowing_sub(offset.1).0, y + offset.0);
            let pos = [rot(x, y), rot(nx, ny)];
            total += usize::from(
                pos.into_iter()
                    .all(|(x, y)| x < map.cols() && y < map.cols())
                    && all_trees(map, &pos),
            );
        });
    });
    total
}
