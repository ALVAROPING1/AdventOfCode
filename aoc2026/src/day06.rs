use std::error::Error;

use crate::prelude::*;
use itertools::Itertools;
use utils_rust::NArray;
use utils_rust::parse::value_list_comma;

pub fn run(input: &str) -> Result<Solution, Box<dyn Error>> {
    let (part1, part2) = solve(&parse_input(input));
    Ok(Solution::default().part1(part1).part2(part2))
}

type Graph = Vec<Vec<usize>>;

#[must_use]
fn parse_input(input: &str) -> Graph {
    let parse = |x: &str| -> usize { x.parse().expect("All values should be integers") };
    let lines = input.lines().map(|line| {
        let (node, connections) = line.split_once('-').expect("There should be a single `-`");
        (parse(node), value_list_comma::<usize>(connections))
    });
    let mut graph = Graph::new();
    for (node, connections) in lines {
        for neighbor in connections {
            let size = node.max(neighbor) + 1;
            if size > graph.len() {
                graph.resize_with(size, Default::default);
            }
            graph[node].push(neighbor);
            graph[neighbor].push(node);
        }
    }
    graph
}

#[must_use]
fn solve(g: &Graph) -> (usize, String) {
    const MSG: &str = "There should be a leftover node";
    let size = g.iter().filter(|x| !x.is_empty()).count().isqrt();
    let mut map = NArray::new(0, [size, size]);
    let mut pos = vec![[0, 0]; g.len()];
    macro_rules! insert {
        ($pos:expr, $node:expr) => {
            map[$pos] = $node;
            pos[$node] = $pos;
        };
    }
    let curr = g
        .iter()
        .find_position(|x| x.len() == 2)
        .expect("There should be a corner")
        .0;
    insert!([0, 0], curr);
    insert!([0, 1], g[curr][0]);
    for x in 2..size {
        let (p, c) = (map[[0, x - 2]], map[[0, x - 1]]);
        let n = *g[c].iter().find(|&&n| n != p && g[n].len() < 4).expect(MSG);
        insert!([0, x], n);
    }
    for y in 1..size {
        for x in 0..size {
            let prev = map[[y - 1, x]];
            let n = *g[prev].iter().find(|&&x| pos[x] == [0, 0]).expect(MSG);
            insert!([y, x], n);
        }
    }

    let coords = [[0, 0], [47, 30], [29, 59], [56, 35]];
    let sub = |b: usize, a: usize| (b - a).cast_signed();
    let delta = |a: [usize; 2], b: [usize; 2]| [sub(b[0], a[0]), sub(b[1], a[1])];
    let mut target = delta(pos[1], pos[2026]);
    let mut pos = delta(pos[1], pos[3]);
    let diff_coords = delta(coords[1], coords[3]);
    assert_ne!(pos[0].abs(), pos[1].abs());
    if pos[0].abs() != diff_coords[0].abs() {
        let swap = |[a, b]: [isize; 2]| [b, a];
        pos = swap(pos);
        target = swap(target);
    }
    let target = |i: usize| coords[1][i].cast_signed() + target[i] * (pos[i] / diff_coords[i]);
    (map[[size / 2, size / 2]], (0..=1).map(target).join(","))
}
