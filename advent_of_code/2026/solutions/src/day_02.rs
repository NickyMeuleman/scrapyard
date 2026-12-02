// Blog writeup with simpler Rust code (I should handle errors in this file, but not in the writeup):
// https://nickymeuleman.netlify.app/blog/aoc2026-day02/

use crate::{AoCData, AoCResult};
use aoc_core::AoCError;
use std::fmt::Display;

#[derive(Debug, Clone)]
pub struct Data<'a>(&'a str);

impl<'a> AoCData<'a> for Data<'a> {
    fn try_new(input: &'a str) -> AoCResult<Self> {
        Ok(Self(input.trim()))
    }

    fn part_1(&self) -> AoCResult<impl Display> {
        let colours = ['r', 'o', 'y', 'g', 'b', 'v'];
        let mut steps = 0;
        let mut curr = 0;

        for c in self.0.chars() {
            let next = colours
                .iter()
                .position(|&x| x == c)
                .ok_or(AoCError::Solving)?;
            steps += if next > curr {
                next - curr
            } else {
                6 - curr + next
            };
            curr = next;
        }

        Ok(steps)
    }

    fn part_2(&self) -> AoCResult<impl Display> {
        let loss = ['o', 'y', 'g', 'b', 'v']
            .iter()
            .position(|&c| self.0.contains(c))
            .map_or(0, |i| 5 - i);
        Ok(self.0.len() * 6 - loss)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part_1_1() {
        let input = "roygbv";
        let data = Data::try_new(input).unwrap();
        let result = data.part_1().unwrap().to_string();
        assert_eq!(result, "11");
    }

    #[test]
    fn part_1_2() {
        let input = "vbgyor";
        let data = Data::try_new(input).unwrap();
        let result = data.part_1().unwrap().to_string();
        assert_eq!(result, "30");
    }

    #[test]
    fn part_1_3() {
        let input = "vvvvvv";
        let data = Data::try_new(input).unwrap();
        let result = data.part_1().unwrap().to_string();
        assert_eq!(result, "35");
    }

    #[test]
    fn part_2_1() {
        let input = "vrvbvg";
        let data = Data::try_new(input).unwrap();
        let result = data.part_2().unwrap().to_string();
        assert_eq!(result, "33");
    }

    #[test]
    fn part_2_2() {
        let input = "groovyyoyo";
        let data = Data::try_new(input).unwrap();
        let result = data.part_2().unwrap().to_string();
        assert_eq!(result, "55");
    }

    #[test]
    fn part_2_3() {
        let input = "roygbvroygbvroygbv";
        let data = Data::try_new(input).unwrap();
        let result = data.part_2().unwrap().to_string();
        assert_eq!(result, "103");
    }
}
