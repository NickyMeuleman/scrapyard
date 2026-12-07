// Blog writeup with simpler Rust code (I should handle errors in this file, but not in the writeup):
// https://nickymeuleman.netlify.app/blog/aoc2026-day07/

use aoc_core::AoCError;

use crate::{AoCData, AoCResult};
use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
};

type Graph<'a> = HashMap<&'a str, HashSet<Instruction<'a>>>;
type Point = (i32, i32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Instruction<'a> {
    At(&'a str, Point),
    From(&'a str, Point, &'a str),
    Between(&'a str, &'a str, &'a str),
}
#[derive(Debug, Clone)]
pub struct Data<'a>(Graph<'a>);

fn find_coords<'a>(
    map: &Graph<'a>,
    name: &'a str,
    cache: &mut HashMap<&'a str, Option<Point>>,
) -> Option<Point> {
    if let Some(&cached) = cache.get(name) {
        return cached;
    }

    // Insert None first to prevent infinite loops if decoys contain cycles
    cache.insert(name, None);

    let pt = map
        .get(name)?
        .iter()
        .find_map(|ins| match *ins {
            Instruction::At(_, pt) => Some(pt),
            Instruction::From(_, (dx, dy), src) => {
                find_coords(map, src, cache).map(|(x, y)| (x + dx, y + dy))
            }
            Instruction::Between(_, a, b) => find_coords(map, a, cache)
                .zip(find_coords(map, b, cache))
                .map(|((x1, y1), (x2, y2))| ((x1 + x2) / 2, (y1 + y2) / 2)),
        })?;

    cache.insert(name, Some(pt));
    Some(pt)
}

const EPS: f64 = 1e-9;

/// One input line as a linear equation:  c1·A + c2·B + … = (x, y)
struct Equation<'a> {
    terms: HashMap<&'a str, f64>,
    rhs: (f64, f64),
}

impl<'a> From<Instruction<'a>> for Equation<'a> {
    fn from(ins: Instruction<'a>) -> Self {
        let (terms, rhs) = match ins {
            // Z = (x, y)
            Instruction::At(z, (x, y)) => (HashMap::from([(z, 1.0)]), (x as f64, y as f64)),
            // Z - S = (dx, dy)
            Instruction::From(z, (dx, dy), s) => {
                (HashMap::from([(z, 1.0), (s, -1.0)]), (dx as f64, dy as f64))
            }
            // 2·Z - A - B = (0, 0)
            Instruction::Between(z, a, b) => {
                (HashMap::from([(z, 2.0), (a, -1.0), (b, -1.0)]), (0.0, 0.0))
            }
        };
        Self { terms, rhs }
    }
}

impl Equation<'_> {
    /// Subtracts a multiple of `other` from `self` so that `var` cancels out.
    fn eliminate(&mut self, var: &str, other: &Self) {
        let Some(&mine) = self.terms.get(var) else {
            return;
        };
        let factor = mine / other.terms[var];

        for (&name, &coeff) in &other.terms {
            *self.terms.entry(name).or_insert(0.0) -= factor * coeff;
        }
        self.rhs.0 -= factor * other.rhs.0;
        self.rhs.1 -= factor * other.rhs.1;

        self.terms.remove(var);
        // drop float dust
        self.terms.retain(|_, c| c.abs() > EPS);
    }
}

impl<'a> AoCData<'a> for Data<'a> {
    fn try_new(input: &'a str) -> AoCResult<Self> {
        fn parse_point(s: &str) -> AoCResult<Point> {
            let (x, y) = s
                .split_once(',')
                .ok_or(AoCError::Parsing)?;
            Ok((x.parse()?, y.parse()?))
        }
        let mut graph = Graph::new();

        for line in input.trim().lines() {
            let words: Vec<_> = line.split_whitespace().collect();

            let (target, instruction) = match words.as_slice() {
                [target, "is", "at", coords] => {
                    (*target, Instruction::At(target, parse_point(coords)?))
                }
                [target, "is", offset, "from", source] => (
                    *target,
                    Instruction::From(target, parse_point(offset)?, source),
                ),
                [target, "is", "between", a, "and", b] => {
                    (*target, Instruction::Between(target, a, b))
                }
                _ => panic!("unexpected instruction format: {line}"),
            };

            graph
                .entry(target)
                .or_default()
                .insert(instruction);
        }

        Ok(Self(graph))
    }

    fn part_1(&self) -> AoCResult<impl Display> {
        let mut cache = HashMap::new();
        let (x, y) = find_coords(&self.0, "SHOVEL", &mut cache).ok_or(AoCError::Solving)?;
        Ok(format!("{x},{y}"))
    }

    fn part_2(&self) -> AoCResult<impl Display> {
        // Invariant: each solved equation's pivot appears in no other equation.
        let mut solved: HashMap<&str, Equation> = HashMap::new();

        for ins in self.0.values().flatten() {
            let mut eq = Equation::from(*ins);

            // Use everything we already know to simplify the new equation.
            for (pivot, known) in &solved {
                eq.eliminate(pivot, known);
            }

            // If anything is left, pick one of its variables as the new pivot.
            let Some(&pivot) = eq.terms.keys().next() else {
                continue;
            };

            // Remove that pivot from every earlier equation.
            for known in solved.values_mut() {
                known.eliminate(pivot, &eq);
            }

            solved.insert(pivot, eq);
        }

        let row = solved
            .get("X")
            .filter(|row| row.terms.len() == 1)
            .expect("X isn't pinned down by the instructions");

        let scale = row
            .terms
            .get("X")
            .ok_or(AoCError::Solving)?;
        Ok(format!(
            "{},{}",
            (row.rhs.0 / scale).round() as i64,
            (row.rhs.1 / scale).round() as i64
        ))
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part_1() {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        let data = Data::try_new(input).unwrap();
        let result = data.part_1().unwrap().to_string();
        assert_eq!(result, "10185,13797");
    }
}
