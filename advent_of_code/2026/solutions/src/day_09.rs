// Blog writeup with simpler Rust code (I should handle errors in this file, but not in the writeup):
// https://nickymeuleman.netlify.app/blog/aoc2026-day09/

use crate::{AoCData, AoCResult};
use std::fmt::Display;

type Pos = (usize, usize);

// up, right, down, left
const DIRS: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

// (tile, connects up/right/down/left, print time)
const TRACES: [(char, [bool; 4], usize); 6] = [
    ('|', [true, false, true, false], 2),
    ('-', [false, true, false, true], 3),
    ('F', [false, true, true, false], 5),
    ('7', [false, false, true, true], 7),
    ('L', [true, true, false, false], 11),
    ('J', [true, false, false, true], 13),
];

#[derive(Debug, Clone)]
pub struct Data(Vec<Vec<char>>);

fn connects(tile: char, dir: usize) -> bool {
    TRACES
        .iter()
        .any(|t| t.0 == tile && t.1[dir])
}

/// apply step, bounds check resulting pos
fn step(options: &[Vec<Vec<char>>], (row, col): Pos, dir: usize) -> Option<Pos> {
    let (dr, dc) = DIRS[dir];
    let (r, c) = (row.checked_add_signed(dr)?, col.checked_add_signed(dc)?);
    (r < options.len() && c < options[0].len()).then_some((r, c))
}

/// What can the neighbour in direction `dir` be? (off the grid counts as an obstruction)
fn neighbour(options: &[Vec<Vec<char>>], pos: Pos, dir: usize) -> Vec<char> {
    match step(options, pos, dir) {
        Some((r, c)) => options[r][c].clone(),
        None => vec!['#'],
    }
}

/// every damaged trace starts as "could be anything"
fn build_options(grid: &[Vec<char>]) -> Vec<Vec<Vec<char>>> {
    grid.iter()
        .map(|line| {
            line.iter()
                .map(|&tile| match tile == '.' {
                    true => TRACES.iter().map(|t| t.0).collect(),
                    false => vec![tile],
                })
                .collect()
        })
        .collect()
}

/// add up the traces we are sure about
fn score(options: &[Vec<Vec<char>>]) -> usize {
    options
        .iter()
        .enumerate()
        .flat_map(|(r, line)| {
            line.iter()
                .enumerate()
                .filter_map(move |(c, cell)| {
                    let [tile] = cell.as_slice() else { return None };
                    TRACES
                        .iter()
                        .find(|t| t.0 == *tile)
                        .map(|t| t.2 * (1 + r + 1_000 * c))
                })
        })
        .sum()
}

/// the direction pointing back (half a turn)
fn opposite(dir: usize) -> usize {
    (dir + DIRS.len() / 2) % DIRS.len()
}

fn infer(grid: &[Vec<char>]) -> Vec<Vec<Vec<char>>> {
    let mut options = build_options(grid);

    loop {
        let mut change = false;

        for r in 0..options.len() {
            for c in 0..options[r].len() {
                let before = options[r][c].len();

                for d in 0..DIRS.len() {
                    let choices = neighbour(&options, (r, c), d);
                    let back = opposite(d);
                    let can = choices
                        .iter()
                        .any(|&t| connects(t, back));
                    let must = choices
                        .iter()
                        .all(|&t| connects(t, back));

                    options[r][c].retain(|&t| match connects(t, d) {
                        true => can,
                        false => !must,
                    });
                }

                change |= options[r][c].len() != before;
            }
        }

        if !change {
            break;
        }
    }

    options
}

/// Follows the decided traces from `pos` (entered from side `back`)
/// until it reaches a cell that is still undecided.
fn chain_end(options: &[Vec<Vec<char>>], mut pos: Pos, mut back: usize) -> Pos {
    loop {
        // decided cells have exactly 1 option
        let tile = options[pos.0][pos.1][0];
        let exit = (0..DIRS.len())
            .find(|&d| d != back && connects(tile, d))
            .unwrap();
        pos = step(options, pos, exit).unwrap();
        back = opposite(exit);
        if options[pos.0][pos.1].len() > 1 {
            return pos;
        }
    }
}

/// If the neighbour in `dir` is a decided trace pointing at `pos`,
/// return the far end of the chain it belongs to.
fn attached_chain_end(options: &[Vec<Vec<char>>], pos: Pos, dir: usize) -> Option<Pos> {
    let (r, c) = step(options, pos, dir)?;
    let [tile] = options[r][c].as_slice() else {
        return None;
    };
    connects(*tile, opposite(dir)).then(|| chain_end(options, (r, c), opposite(dir)))
}

/// Directions `pos` must not connect to, because that would close a loop too early.
fn loop_closers(options: &[Vec<Vec<char>>], pos: Pos) -> Vec<usize> {
    let ends: Vec<Pos> = (0..DIRS.len())
        .filter_map(|dir| attached_chain_end(options, pos, dir))
        .collect();

    (0..DIRS.len())
        .filter(|&d| {
            ends.iter()
                .any(|&end| step(options, pos, d) == Some(end))
        })
        .collect()
}

fn infer_part2(grid: &[Vec<char>]) -> Vec<Vec<Vec<char>>> {
    let mut options = build_options(grid);

    loop {
        let mut change = false;

        for r in 0..options.len() {
            for c in 0..options[r].len() {
                let before = options[r][c].len();

                for d in 0..DIRS.len() {
                    let choices = neighbour(&options, (r, c), d);
                    let back = opposite(d);
                    let can = choices
                        .iter()
                        .any(|&t| connects(t, back));
                    let must = choices
                        .iter()
                        .all(|&t| connects(t, back));

                    options[r][c].retain(|&t| match connects(t, d) {
                        true => can,
                        false => !must,
                    });
                }

                // never close a loop before the whole board is part of it
                if options[r][c].len() > 1 {
                    let closers = loop_closers(&options, (r, c));
                    options[r][c].retain(|&t| closers.iter().all(|&d| !connects(t, d)));
                }

                change |= options[r][c].len() != before;
            }
        }

        if !change {
            break;
        }
    }

    options
}

impl AoCData<'_> for Data {
    fn try_new(input: &str) -> AoCResult<Self> {
        Ok(Self(
            input
                .lines()
                .map(|line| line.chars().collect())
                .collect(),
        ))
    }

    fn part_1(&self) -> AoCResult<impl Display> {
        Ok(score(&infer(&self.0)))
    }

    fn part_2(&self) -> AoCResult<impl Display> {
        Ok(score(&infer_part2(&self.0)))
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const INPUT: &str = "...#..
......
F...F.
L..7..
......
...#..";

    #[test]
    fn part_1() {
        let data = Data::try_new(INPUT).unwrap();
        let result = data.part_1().unwrap().to_string();
        assert_eq!(result, "290521");
    }

    #[test]
    fn part_2() {
        let data = Data::try_new(INPUT).unwrap();
        let result = data.part_2().unwrap().to_string();
        assert_eq!(result, "662985");
    }
}
