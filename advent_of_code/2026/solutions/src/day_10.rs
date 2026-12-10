// Blog writeup with simpler Rust code (I should handle errors in this file, but not in the writeup):
// https://nickymeuleman.netlify.app/blog/aoc2026-day10/

use aoc_core::AoCError;

use crate::{AoCData, AoCResult};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashSet, VecDeque},
    fmt::Display,
};

type Region = Vec<Vec<char>>;
type Pos = (usize, usize); // (row, col)

#[derive(Debug, Clone)]
pub struct Data(Vec<Region>);

/// Every region is surrounded by crystals, so these never step off the grid.
fn neighbours((row, col): Pos) -> [Pos; 4] {
    [
        (row - 1, col),
        (row, col + 1),
        (row + 1, col),
        (row, col - 1),
    ]
}

fn find_robots(region: &Region) -> Vec<Pos> {
    let mut positions = Vec::new();
    for (row, tiles) in region.iter().enumerate() {
        for (col, &tile) in tiles.iter().enumerate() {
            if tile == '@' {
                positions.push((row, col));
            }
        }
    }
    positions
}

fn shortest(region: &Region, pos: Pos) -> AoCResult<usize> {
    let mut seen = vec![vec![false; region[0].len()]; region.len()];
    seen[pos.0][pos.1] = true;
    let mut q = VecDeque::from([(pos, 0)]);

    while let Some(((row, col), steps)) = q.pop_front() {
        if region[row][col] == 'S' {
            return Ok(steps);
        }

        for (n_row, n_col) in neighbours((row, col)) {
            if region[n_row][n_col] != '#' && !seen[n_row][n_col] {
                seen[n_row][n_col] = true;
                q.push_back(((n_row, n_col), steps + 1));
            }
        }
    }

    Err(AoCError::Solving)
}

fn find_shelters(region: &Region) -> Vec<Pos> {
    let mut positions = Vec::new();
    for (row, tiles) in region.iter().enumerate() {
        for (col, &tile) in tiles.iter().enumerate() {
            if tile == 'S' {
                positions.push((row, col));
            }
        }
    }
    positions
}

/// For every tile, how many instructions a robot needs to reach a shelter.
fn dists_to_shelter(region: &Region) -> Vec<Vec<usize>> {
    let mut dists = vec![vec![usize::MAX; region[0].len()]; region.len()];
    let mut q = VecDeque::new();

    for (row, col) in find_shelters(region) {
        dists[row][col] = 0;
        q.push_back((row, col));
    }

    while let Some((row, col)) = q.pop_front() {
        for (n_row, n_col) in neighbours((row, col)) {
            if region[n_row][n_col] != '#' && dists[n_row][n_col] == usize::MAX {
                dists[n_row][n_col] = dists[row][col] + 1;
                q.push_back((n_row, n_col));
            }
        }
    }

    dists
}

/// No robot can reach its shelter faster than it would on its own, so we need
/// at least as many instructions as the robot that is farthest away.
fn get_heuristic(steps: usize, robots: &[Pos], dists: &[Vec<usize>]) -> usize {
    // steps used so far + most we could still need.
    steps
        + robots
            .iter()
            .map(|&(row, col)| dists[row][col])
            .max()
            .unwrap_or(0)
}

fn fewest_broadcast_steps(region: &Region) -> AoCResult<usize> {
    let dists = dists_to_shelter(region);
    let robots = find_robots(region);
    let steps = 0;
    let heuristic = get_heuristic(steps, &robots, &dists);
    // Always continue with the smallest heuristic
    // `Reverse` makes the heap pop the smallest value first.
    let mut q = BinaryHeap::from([Reverse((heuristic, steps, robots))]);
    let mut seen = HashSet::new();

    while let Some(Reverse((_, steps, robots))) = q.pop() {
        // The first time robot positions are popped is the cheapest, ignore future pops with the same positions.
        if !seen.insert(robots.clone()) {
            continue;
        }

        if robots
            .iter()
            .all(|&(row, col)| region[row][col] == 'S')
        {
            return Ok(steps);
        }

        for dir in 0..4 {
            // Every robot takes a step in dir, unless a crystal is in the way.
            let new_robots: Vec<Pos> = robots
                .iter()
                .map(|&pos| {
                    let (n_row, n_col) = neighbours(pos)[dir];
                    if region[n_row][n_col] == '#' {
                        pos
                    } else {
                        (n_row, n_col)
                    }
                })
                .collect();

            if !seen.contains(&new_robots) {
                let new_steps = steps + 1;
                let new_heuristic = get_heuristic(new_steps, &new_robots, &dists);
                q.push(Reverse((new_heuristic, new_steps, new_robots)));
            }
        }
    }

    Err(AoCError::Solving)
}

impl AoCData<'_> for Data {
    fn try_new(input: &str) -> AoCResult<Self> {
        Ok(Self(
            input
                .split("\n\n")
                .map(|region| {
                    region
                        .lines()
                        .map(|line| line.chars().collect())
                        .collect()
                })
                .collect(),
        ))
    }

    fn part_1(&self) -> AoCResult<impl Display> {
        self.0
            .iter()
            .try_fold(1_u64, |acc, region| {
                let region_sum: u64 = find_robots(region)
                    .into_iter()
                    .try_fold(0_u64, |sum, pos| {
                        shortest(region, pos).map(|steps| sum + steps as u64)
                    })?;
                Ok(acc * region_sum)
            })
    }

    fn part_2(&self) -> AoCResult<impl Display> {
        self.0
            .iter()
            .try_fold(1_u64, |acc, region| {
                fewest_broadcast_steps(region).map(|steps| acc * steps as u64)
            })
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part_1() {
        let input = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
        let data = Data::try_new(input).unwrap();
        let result = data.part_1().unwrap().to_string();
        assert_eq!(result, "48384");
    }

    #[test]
    fn part_2() {
        let input = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";
        let data = Data::try_new(input).unwrap();
        let result = data.part_2().unwrap().to_string();
        assert_eq!(result, "21");
    }
}
