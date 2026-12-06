use std::error::Error;

use crate::prelude::*;
use itertools::Itertools;
use utils_rust::NArray;
use utils_rust::parse::value_list_comma;

pub fn run(input: &str) -> Result<Solution, Box<dyn Error>> {
    let graph = parse_input(input);
    Ok(Solution::default()
        .part1(part1(&graph))
        .part2(part2(&graph)))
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
        let insert = |graph: &mut Graph, n| {
            if n >= graph.len() {
                graph.resize_with(n + 1, Default::default);
            }
        };
        insert(&mut graph, node);
        for neighbor in connections {
            insert(&mut graph, neighbor);
            graph[node].push(neighbor);
            graph[neighbor].push(node);
        }
    }
    graph
}

#[must_use]
fn part1(g: &Graph) -> usize {
    let nodes = g.iter().filter(|x| !x.is_empty()).count();
    let size = nodes.isqrt();
    let mut curr = g
        .iter()
        .enumerate()
        .find(|(_, x)| x.len() == 2)
        .expect("There should be a corner");
    let mut prev = [0, 0];
    for _ in 0..size / 2 {
        let neighbors = curr.1.iter().filter(|n| !prev.contains(n));
        prev = utils_rust::collect_array(neighbors.copied());
        let next = *g[prev[0]]
            .iter()
            .filter(|&&x| x != curr.0)
            .find(|x| g[prev[1]].contains(x))
            .expect("There should be a next node");
        curr = (next, &g[next]);
    }
    curr.0
}

#[must_use]
fn part2(g: &Graph) -> String {
    let nodes = g.iter().filter(|x| !x.is_empty()).count();
    let size = nodes.isqrt();
    let mut map = NArray::new(0, [size, size]);
    let mut resolved = vec![[0, 0]; g.len()];
    let curr = g
        .iter()
        .enumerate()
        .find(|(_, x)| x.len() == 2)
        .expect("There should be a corner");
    macro_rules! insert {
        ($pos:expr, $node:expr) => {
            let pos = $pos;
            let node = $node;
            map[pos] = node;
            resolved[node] = pos;
        };
    }
    insert!([0, 0], curr.0);
    insert!([0, 1], curr.1[0]);
    insert!([1, 0], curr.1[1]);
    for i in 2..size {
        let x = *g[map[[0, i - 1]]]
            .iter()
            .find(|&x| resolved[*x] == [0, 0] && !g[map[[1, i - 2]]].contains(x))
            .expect("There should be a leftover node");
        insert!([0, i], x);
        for j in 1..=i {
            let x = *g[map[[j - 1, i - j]]]
                .iter()
                .find(|&&x| resolved[x] == [0, 0])
                .expect("There should be a leftover node");
            insert!([j, i - j], x);
        }
    }
    for i in 1..size {
        for j in 0..size - i {
            let x = *g[map[[i + j - 1, size - 1 - j]]]
                .iter()
                .find(|&&x| resolved[x] == [0, 0])
                .expect("There should be a leftover node");
            insert!([i + j, size - 1 - j], x);
        }
    }
    let coords = [[0, 0], [47, 30], [29, 59], [56, 35]];
    let sub = |b: usize, a: usize| (b - a).cast_signed();
    let delta = |a: [usize; 2], b: [usize; 2]| [sub(b[0], a[0]), sub(b[1], a[1])];
    let mut diff_pos = delta(resolved[1], resolved[3]);
    let mut diff_target = delta(resolved[1], resolved[2026]);
    let diff_coords = delta(coords[1], coords[3]);
    assert_ne!(diff_pos[0].abs(), diff_pos[1].abs());
    if diff_pos[0].abs() != diff_coords[0].abs() {
        let swap = |[a, b]: [isize; 2]| [b, a];
        diff_pos = swap(diff_pos);
        diff_target = swap(diff_target);
    }
    let target = [
        coords[1][0].cast_signed() + diff_target[0] * (diff_pos[0] / diff_coords[0]),
        coords[1][1].cast_signed() + diff_target[1] * (diff_pos[1] / diff_coords[1]),
    ];
    target.iter().join(",")
}
