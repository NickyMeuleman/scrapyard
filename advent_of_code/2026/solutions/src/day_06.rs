// Blog writeup with simpler Rust code (I should handle errors in this file, but not in the writeup):
// https://nickymeuleman.netlify.app/blog/aoc2026-day06/

use aoc_core::AoCError;

use crate::{AoCData, AoCResult};
use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
};

type Graph = HashMap<i32, HashSet<i32>>;
type Point = (i64, i64);

#[derive(Debug, Clone)]
pub struct Data(Graph);

/// Give every light a position.
/// The orientation is arbitrary (we may walk the first edge in either direction)
fn build_grid(graph: &Graph) -> HashMap<i32, Point> {
    let size = graph.len().isqrt() as i64;
    let corner = *graph
        .iter()
        .find(|(_, n)| n.len() == 2)
        .expect("expected a corner")
        .0;

    let mut grid = HashMap::from([(corner, (0, 0))]);
    let mut last_row = vec![corner];

    // Top row: walk along the border
    for col in 1..size {
        let prev = last_row[last_row.len() - 1];
        let next = *graph[&prev]
            .iter()
            .find(|id| !grid.contains_key(id) && graph[id].len() <= 3)
            .expect("expected a border light");
        grid.insert(next, (0, col));
        last_row.push(next);
    }

    // Every other row: the light below `above` is its only unplaced neighbour.
    for row in 1..size {
        last_row = last_row
            .iter()
            .zip(0..)
            .map(|(above, col)| {
                let below = *graph[above]
                    .iter()
                    .find(|id| !grid.contains_key(id))
                    .expect("expected a light below");
                grid.insert(below, (row, col));
                below
            })
            .collect();
    }

    grid
}

/// The 8 ways to rotate/flip a square, as three boolean choices.
fn orient((row, col): Point, variant: u8) -> Point {
    let swap_axes = variant & 1 != 0;
    let flip_first = variant & 2 != 0;
    let flip_second = variant & 4 != 0;

    let (first, second) = if swap_axes { (col, row) } else { (row, col) };
    (
        if flip_first { -first } else { first },
        if flip_second { -second } else { second },
    )
}

impl AoCData<'_> for Data {
    fn try_new(input: &str) -> AoCResult<Self> {
        let mut graph = Graph::new();
        for line in input.lines() {
            let (from, to) = line.split_once("-").unwrap();
            let from = from.parse().unwrap();
            for id in to
                .split(",")
                .map(|s| s.parse().unwrap())
            {
                graph
                    .entry(from)
                    .or_default()
                    .insert(id);
                graph
                    .entry(id)
                    .or_default()
                    .insert(from);
            }
        }
        Ok(Self(graph))
    }

    fn part_1(&self) -> AoCResult<impl Display> {
        let mut graph = self.0.clone();

        while graph.len() > 1 {
            let border: Vec<_> = graph
                .iter()
                .filter(|(_, neighbours)| neighbours.len() < 4)
                .map(|(&id, _)| id)
                .collect();

            if border.is_empty() {
                break;
            }

            for id in &border {
                graph.remove(id);
            }

            for neighbours in graph.values_mut() {
                neighbours.retain(|id| !border.contains(id));
            }
        }

        Ok(graph
            .into_keys()
            .next()
            .expect("expected a center light"))
    }

    fn part_2(&self) -> AoCResult<impl Display> {
        const ANCHORS: [(i32, Point); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
        let grid = build_grid(&self.0);
        let (target_id, (target_row, target_col)) = ANCHORS[0];

        for variant in 0..8 {
            // Orient, then slide so the first anchor lands exactly on its target.
            let (row, col) = orient(grid[&target_id], variant);
            let (d_row, d_col) = (target_row - row, target_col - col);

            let place = |id: i32| {
                let (row, col) = orient(grid[&id], variant);
                (row + d_row, col + d_col)
            };

            if ANCHORS
                .iter()
                .all(|&(id, target)| place(id) == target)
            {
                let (row, col) = place(2026);
                return Ok(format!("{row},{col}"));
            }
        }

        Err(AoCError::Solving)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part_1() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        let data = Data::try_new(input).unwrap();
        let result = data.part_1().unwrap().to_string();
        assert_eq!(result, "6");
    }
}
