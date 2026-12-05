// Blog writeup with simpler Rust code (I should handle errors in this file, but not in the writeup):
// https://nickymeuleman.netlify.app/blog/aoc2026-day05/

use crate::{AoCData, AoCResult};
use std::{
    collections::{HashSet, VecDeque},
    fmt::Display,
};

#[derive(Debug, Clone)]
pub struct Data(Vec<Button>);

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(u32),
    Mul(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

fn press(button: Button, val: u32) -> u32 {
    match button {
        Button::Append(d) => val * 10 + d,
        Button::Mul(n) => val * n,
        Button::Div(n) => val / n,
        Button::Bksp => val / 10,
        Button::Oct => {
            let mut n = val;
            let mut res = 0;
            let mut place = 1;
            while n > 0 {
                res += (n % 8) * place;
                n /= 8;
                place *= 10;
            }
            res
        }
        Button::Replace(from, to) => {
            if val == 0 {
                return if from == 0 { to } else { 0 };
            }
            let mut n = val;
            let mut res = 0;
            let mut place = 1;
            while n > 0 {
                let digit = n % 10;
                res += if digit == from { to } else { digit } * place;
                n /= 10;
                place *= 10;
            }
            res
        }
    }
}

fn sum_reachable(buttons: &[Button], max_steps: Option<usize>, max_val: Option<u32>) -> u64 {
    let mut visited = HashSet::from([0]);
    let mut queue = VecDeque::from([(0, 0)]);

    while let Some((val, steps)) = queue.pop_front() {
        if max_steps.is_some_and(|limit| steps == limit) {
            continue;
        }

        for &btn in buttons {
            let next = press(btn, val);

            if max_val.is_some_and(|cap| next > cap) {
                continue;
            }

            if visited.insert(next) {
                queue.push_back((next, steps + 1));
            }
        }
    }

    visited.into_iter().map(u64::from).sum()
}

impl AoCData<'_> for Data {
    fn try_new(input: &str) -> AoCResult<Self> {
        Ok(Self(
            input
                .split_ascii_whitespace()
                .map(|tok| match tok.trim_matches(['[', ']']) {
                    "oct" => Button::Oct,
                    "bksp" => Button::Bksp,
                    s if s.starts_with('*') => Button::Mul(s[1..].parse().unwrap()),
                    s if s.starts_with('/') => Button::Div(s[1..].parse().unwrap()),
                    s if s.contains("->") => {
                        let (a, b) = s.split_once("->").unwrap();
                        Button::Replace(a.parse().unwrap(), b.parse().unwrap())
                    }
                    s => Button::Append(s.parse().unwrap()),
                })
                .collect(),
        ))
    }

    fn part_1(&self) -> AoCResult<impl Display> {
        Ok(sum_reachable(&self.0, Some(3), None))
    }

    fn part_2(&self) -> AoCResult<impl Display> {
        Ok(sum_reachable(&self.0, None, Some(9999)))
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part_1() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let data = Data::try_new(input).unwrap();
        let result = data.part_1().unwrap().to_string();
        assert_eq!(result, "4268");
    }

    #[test]
    fn part_2() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let data = Data::try_new(input).unwrap();
        let result = data.part_2().unwrap().to_string();
        assert_eq!(result, "35332647");
    }
}
