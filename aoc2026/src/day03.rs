use std::error::Error;

use crate::prelude::*;
use utils_rust::parse::Str2D;

pub fn run(input: &str) -> Result<Solution, Box<dyn Error>> {
    let map = Str2D::new(input);
    Ok(Solution::default().part1(part1(&map)).part2(part2(&map)))
}

fn for_each_tree(map: &Str2D, mut f: impl FnMut(usize, usize)) {
    for y in 0..(map.rows() - 1) {
        for x in 0..(map.cols() - 1) {
            if map.char(&(x, y)) == '#' {
                f(x, y);
            }
        }
    }
}

#[must_use]
fn all_trees(map: &Str2D, (x, y): (usize, usize), (off_x, off_y): (usize, usize)) -> bool {
    let (nx, ny) = (x + off_x, y + off_y);
    let pos = [(nx, ny), (x - off_y, y + off_x), (nx - off_y, ny + off_x)];
    pos.into_iter().all(|(x, y)| map.char(&(x, y)) == '#')
}

#[must_use]
fn part1(map: &Str2D) -> usize {
    let mut total = 0;
    for_each_tree(map, |x, y| {
        for offset in 1..std::cmp::min(map.rows() - y, map.cols() - x) {
            total += usize::from(all_trees(map, (x, y), (offset, 0)));
        }
    });
    total
}

#[must_use]
fn part2(map: &Str2D) -> usize {
    let mut total = 0;
    for_each_tree(map, |x, y| {
        // Due to symmetry, we only need to check squares rotated by [0, 90) degrees clockwise
        // around the top-left corner. Corner positions refer to their location before rotation.
        // With this, bottom-left corner will always be the furthest to the left, the top-right the
        // furthest to the right, and the bottom-right the furthest down

        // Search for possible locations of the top-right corner, which determines the location of
        // the other corners
        // Vertical offset of top-right corner can't be larger than the space to the left for the
        // bottom-left corner to be inbounds
        for offset_y in 0..std::cmp::min(map.rows() - y, x + 1) {
            // Horizontal offset of top-right corner can't be larger than the space below it for the
            // bottom-right corner to be inbounds
            for offset_x in 1..std::cmp::min(map.rows() - (y + offset_y), map.cols() - x) {
                total += usize::from(all_trees(map, (x, y), (offset_x, offset_y)));
            }
        }
    });
    total
}
