use std::error::Error;

use crate::prelude::*;
use utils_rust::parse::Str2D;

pub fn run(input: &str) -> Result<Solution, Box<dyn Error>> {
    let map = Str2D::new(input);
    Ok(Solution::default().part1(part1(&map)).part2(part2(&map)))
}

type Vec2D = (usize, usize);

fn for_each_tree(map: &Str2D, (sx, sy): Vec2D, (mx, my): Vec2D, mut f: impl FnMut(usize, usize)) {
    for y in sy..my {
        for x in sx..mx {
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
    for_each_tree(map, (0, 0), (map.cols() - 1, map.rows() - 1), |x, y| {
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
    for_each_tree(map, (0, 0), (map.cols() - 1, map.rows() - 1), |x, y| {
        // Calculate bounds where the top-right corner of the square has to be for the bottom-left
        // corner to be within the bounds of the map to limit search space
        let bounds = (
            x + std::cmp::min(map.rows() - y, map.cols() - x),
            y + std::cmp::min(map.rows() - y, x + 1),
        );
        for_each_tree(map, (x + 1, y), bounds, |nx, ny| {
            // Vector from top-left to top-right corner
            let offset = (nx - x, ny - y);
            // Calculate bottom corners and check if there are trees at the corresponding positions
            let rot = |x: usize, y: usize| (x - offset.1, y + offset.0);
            let pos = [rot(x, y), rot(nx, ny)];
            // Only bottom-right corner might be out of bounds
            total +=
                usize::from(pos[1].0 < map.cols() && pos[1].1 < map.cols() && all_trees(map, &pos));
        });
    });
    total
}
