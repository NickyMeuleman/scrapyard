// Blog writeup with simpler Rust code (I should handle errors in this file, but not in the writeup):
// https://nickymeuleman.netlify.app/blog/aoc2026-day11/

use aoc_core::AoCError;

use crate::{AoCData, AoCResult};
use std::fmt::Display;
use std::range::RangeInclusive;

type Range = RangeInclusive<i64>;

#[derive(Debug, Clone, Copy)]
enum Operation {
    AccPlusX(i64),  // acc = acc + X
    XMinusAcc(i64), // acc = X - acc
}

#[derive(Debug, Clone, Copy)]
enum Condition {
    AccLessThan(i64),    // ... if acc < Y
    AccGreaterThan(i64), // ... if acc > Y
}

#[derive(Debug, Clone, Copy)]
struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

#[derive(Debug, Clone)]
pub struct Data(Vec<Instruction>);

fn parse_instruction(line: &str) -> AoCResult<Instruction> {
    let tokens: Vec<_> = line.split_whitespace().collect();
    let op_rhs = *tokens.get(2).ok_or(AoCError::Parsing)?;

    // "acc = acc + X" or "acc = X - acc"
    let operation = if op_rhs == "acc" {
        let x_str = *tokens.get(4).ok_or(AoCError::Parsing)?;
        Operation::AccPlusX(x_str.parse()?)
    } else {
        Operation::XMinusAcc(op_rhs.parse()?)
    };

    // optionally followed by "if acc < Y" or "if acc > Y"
    let condition = match tokens.get(7) {
        None => None,
        Some(&op) => {
            let y_str = *tokens.get(8).ok_or(AoCError::Parsing)?;
            let y = y_str.parse()?;
            let cond = match op {
                "<" => Condition::AccLessThan(y),
                ">" => Condition::AccGreaterThan(y),
                _ => return Err(AoCError::Parsing),
            };
            Some(cond)
        }
    };

    Ok(Instruction {
        operation,
        condition,
    })
}

impl Operation {
    fn apply(self, acc: i64) -> i64 {
        match self {
            Operation::AccPlusX(x) => acc + x,
            Operation::XMinusAcc(x) => x - acc,
        }
    }

    // Values `acc` must have before this op to end up with `after`.
    fn undo(self, after: &Range) -> Range {
        match self {
            // acc + X is in low..=high  <=>  acc is in (low - X)..=(high - X)
            Operation::AccPlusX(x) => Range::from((after.start - x)..=(after.last - x)),
            // X - acc is in low..=high  <=>  acc is in (X - high)..=(X - low)
            Operation::XMinusAcc(x) => Range::from((x - after.last)..=(x - after.start)),
        }
    }
}

impl Condition {
    fn holds(self, acc: i64) -> bool {
        match self {
            Condition::AccLessThan(y) => acc < y,
            Condition::AccGreaterThan(y) => acc > y,
        }
    }

    /// The values of acc for which the instruction is run.
    fn run_for(self) -> Range {
        match self {
            Condition::AccLessThan(y) => Range::from(i64::MIN..=(y - 1)),
            Condition::AccGreaterThan(y) => Range::from((y + 1)..=i64::MAX),
        }
    }

    /// The values of acc for which the instruction is skipped.
    fn skip_for(self) -> Range {
        match self {
            Condition::AccLessThan(y) => Range::from(y..=i64::MAX),
            Condition::AccGreaterThan(y) => Range::from(i64::MIN..=y),
        }
    }
}

impl Instruction {
    fn run(self, acc: i64) -> i64 {
        if self
            .condition
            .is_none_or(|c| c.holds(acc))
        {
            self.operation.apply(acc)
        } else {
            acc
        }
    }

    /// Ranges of `acc` before the instruction that produce one of the desired ranges after it.
    fn undo(self, after: &[Range]) -> Vec<Range> {
        let mut before = Vec::new();

        for range in after {
            let ran = self.operation.undo(range);

            match self.condition {
                // unconditional
                None => before.push(ran),
                // conditional
                Some(cond) => {
                    // ran: condition held
                    if let Some(r) = intersect(&ran, &cond.run_for()) {
                        before.push(r);
                    }
                    // skipped: acc unchanged
                    if let Some(r) = intersect(range, &cond.skip_for()) {
                        before.push(r);
                    }
                }
            }
        }

        merge(before)
    }
}

/// The part of a that is also in b, if there is any.
fn intersect(a: &Range, b: &Range) -> Option<Range> {
    let low = a.start.max(b.start);
    let high = a.last.min(b.last);
    (low <= high).then_some(Range::from(low..=high))
}

/// Sort and merge overlapping / adjacent ranges.
fn merge(mut ranges: Vec<Range>) -> Vec<Range> {
    ranges.sort_by_key(|r| r.start);

    let mut merged: Vec<Range> = Vec::new();
    for range in ranges {
        if let Some(r) = merged.last_mut()
            && range.start <= r.last + 1
        {
            let new_end = r.last.max(range.last);
            *r = Range::from(r.start..=new_end);
        } else {
            merged.push(range);
        }
    }

    merged
}

impl AoCData<'_> for Data {
    fn try_new(input: &str) -> AoCResult<Self> {
        let instructions = input
            .lines()
            .map(parse_instruction)
            .collect::<AoCResult<Vec<_>>>()?;

        Ok(Self(instructions))
    }

    fn part_1(&self) -> AoCResult<impl Display> {
        Ok(self
            .0
            .iter()
            .fold(2026, |acc, instruction| instruction.run(acc)))
    }

    /// Work backwards from the target.
    /// Start with a range that produces the item number and undo instructions in reverse.
    /// End up with a list of ranges that can produce the target when ran forward.
    fn part_2(&self) -> AoCResult<impl Display> {
        let mut ranges = vec![Range::from(2026..=2026)];
        for instruction in self.0.iter().rev() {
            ranges = instruction.undo(&ranges);
        }
        Ok(ranges
            .iter()
            .map(|r| r.last - r.start + 1)
            .sum::<i64>())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const INPUT: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn part_1() {
        let data = Data::try_new(INPUT).unwrap();
        let result = data.part_1().unwrap().to_string();
        assert_eq!(result, "3545");
    }

    #[test]
    fn part_2() {
        let data = Data::try_new(INPUT).unwrap();
        let result = data.part_2().unwrap().to_string();
        assert_eq!(result, "40");
    }
}
