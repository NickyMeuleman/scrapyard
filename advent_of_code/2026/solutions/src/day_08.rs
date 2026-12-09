// Blog writeup with simpler Rust code (I should handle errors in this file, but not in the writeup):
// https://nickymeuleman.netlify.app/blog/aoc2026-day08/

use crate::{AoCData, AoCResult};
use std::fmt::Display;

#[derive(Debug, Clone)]
pub struct Data<'a> {
    seed: &'a [u8],
    start: u64,
    length: u64,
}

fn byte_at(seed: &[u8], mut idx: u64) -> u8 {
    let seed_len = seed.len() as u64;
    while idx >= seed_len {
        // How many characters past the original seed are we?
        let mut offset = idx - seed_len;
        // Skip past the blocks added by steps 1, 2, 3, ...
        let step = (8 * offset + 1).isqrt().div_ceil(2);
        offset -= step * (step - 1) / 2;
        // `offset` is now the slot within this step's reversed copy of
        // seed[step - 1 ..= 2 * step - 2]
        idx = (2 * step - 2) - offset;
    }
    seed[idx as usize]
}

impl<'a> AoCData<'a> for Data<'a> {
    fn try_new(input: &'a str) -> AoCResult<Self> {
        let mut lines = input.lines();
        let seed = lines
            .next()
            .unwrap()
            .trim_start_matches("Seed: ")
            .as_bytes();
        let start = lines
            .next()
            .unwrap()
            .trim_start_matches("Password start: ")
            .parse()
            .unwrap();
        let length = lines
            .next()
            .unwrap()
            .trim_start_matches("Password length: ")
            .parse()
            .unwrap();
        Ok(Self {
            seed,
            start,
            length,
        })
    }

    fn part_1(&self) -> AoCResult<impl Display> {
        let start = self.start - 1;
        Ok((start..start + self.length)
            .map(|i| byte_at(self.seed, i) as char)
            .collect::<String>())
    }

    fn part_2(&self) -> AoCResult<impl Display> {
        let start = self.start - 1 + 100_000_000_000_000;
        Ok((start..start + self.length)
            .map(|i| byte_at(self.seed, i) as char)
            .collect::<String>())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const INPUT: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn part_1() {
        let data = Data::try_new(INPUT).unwrap();
        let result = data.part_1().unwrap().to_string();
        assert_eq!(result, "dceacbed");
    }

    #[test]
    fn part_2() {
        let data = Data::try_new(INPUT).unwrap();
        let result = data.part_2().unwrap().to_string();
        assert_eq!(result, "edebcaac");
    }
}
