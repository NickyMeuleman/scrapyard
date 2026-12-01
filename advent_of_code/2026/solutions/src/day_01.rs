// Blog writeup with simpler Rust code (I should handle errors in this file, but not in the writeup):
// https://nickymeuleman.netlify.app/blog/aoc2026-day01/

use crate::{AoCData, AoCResult};
use itertools::Itertools;
use std::{collections::HashMap, fmt::Display};

#[derive(Debug, Clone)]
pub struct Data<'a>(&'a str);

fn get_counts(input: &str) -> HashMap<i32, usize> {
    input
        .lines()
        .filter_map(|line| line.parse().ok())
        .counts()
}

impl<'a> AoCData<'a> for Data<'a> {
    fn try_new(input: &'a str) -> AoCResult<Self> {
        Ok(Self(input))
    }

    fn part_1(&self) -> AoCResult<impl Display> {
        let result: i32 = get_counts(self.0)
            .iter()
            .k_largest_by_key(3, |&(_, count)| count)
            .map(|(id, _)| id)
            .product();
        Ok(result)
    }

    fn part_2(&self) -> AoCResult<impl Display> {
        let result: i32 = get_counts(self.0)
            .iter()
            .k_smallest_by_key(3, |&(_, count)| count)
            .map(|(id, _)| id)
            .product();
        Ok(result)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part_1() {
        let data = Data::try_new(INPUT).unwrap();
        let result = data.part_1().unwrap().to_string();
        assert_eq!(result, "186276");
    }

    #[test]
    fn part_2() {
        let data = Data::try_new(INPUT).unwrap();
        let result = data.part_2().unwrap().to_string();
        assert_eq!(result, "193050");
    }
}
