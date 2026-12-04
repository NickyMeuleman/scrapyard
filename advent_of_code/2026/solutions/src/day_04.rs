// Blog writeup with simpler Rust code (I should handle errors in this file, but not in the writeup):
// https://nickymeuleman.netlify.app/blog/aoc2026-day04/

use crate::{AoCData, AoCResult};
use std::fmt::Display;

#[derive(Debug, Clone)]
pub struct Data<'a>(&'a str);

fn min_instructions(barcode: &str) -> usize {
    let chars: Vec<char> = barcode.chars().collect();

    for pattern_len in 1..chars.len() {
        if fits_pattern(&chars, pattern_len) {
            return pattern_len;
        }
    }

    chars.len()
}

fn fits_pattern(chars: &[char], pattern_len: usize) -> bool {
    for index in 0..pattern_len {
        let mut expected = None;

        for &ch in chars[index..]
            .iter()
            .step_by(pattern_len)
        {
            if ch == '?' {
                continue;
            }

            match expected {
                None => expected = Some(ch),
                Some(colour) if colour != ch => return false,
                Some(_) => {}
            }
        }
    }

    true
}

impl<'a> AoCData<'a> for Data<'a> {
    fn try_new(input: &'a str) -> AoCResult<Self> {
        Ok(Self(input))
    }

    fn part_1(&self) -> AoCResult<impl Display> {
        Ok(self
            .0
            .lines()
            .map(min_instructions)
            .sum::<usize>())
    }

    fn part_2(&self) -> AoCResult<impl Display> {
        let barcode: String = self
            .0
            .chars()
            .filter(|&c| c != '\n')
            .collect();
        Ok(min_instructions(&barcode))
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part_1() {
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        let data = Data::try_new(input).unwrap();
        let result = data.part_1().unwrap().to_string();
        assert_eq!(result, "16");
    }

    #[test]
    fn part_2() {
        let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        let data = Data::try_new(input).unwrap();
        let result = data.part_2().unwrap().to_string();
        assert_eq!(result, "16");
    }
}
