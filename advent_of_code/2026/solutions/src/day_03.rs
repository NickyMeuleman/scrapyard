// Blog writeup with simpler Rust code (I should handle errors in this file, but not in the writeup):
// https://nickymeuleman.netlify.app/blog/aoc2026-day03/

use crate::{AoCData, AoCResult};
use std::fmt::Display;

#[derive(Debug, Clone)]
pub struct Data<'a>(Vec<&'a [u8]>);

impl<'a> AoCData<'a> for Data<'a> {
    fn try_new(input: &'a str) -> AoCResult<Self> {
        let grid: Vec<&[u8]> = input
            .lines()
            .map(str::as_bytes)
            .collect();
        Ok(Self(grid))
    }

    fn part_1(&self) -> AoCResult<impl Display> {
        let rows = self.0.len();
        let cols = self.0[0].len();

        let mut count = 0;
        for row in 0..rows {
            for col in 0..cols {
                if self.0[row][col] != b'#' {
                    continue;
                }

                let max_size = (rows - row).min(cols - col);
                for size in 1..max_size {
                    if self.0[row + size][col] == b'#'
                        && self.0[row][col + size] == b'#'
                        && self.0[row + size][col + size] == b'#'
                    {
                        count += 1;
                    }
                }
            }
        }

        Ok(count)
    }

    fn part_2(&self) -> AoCResult<impl Display> {
        let rows = self.0.len() as i32;
        let cols = self.0[0].len() as i32;

        let is_tree = |(row, col): (i32, i32)| -> bool {
            (0..rows).contains(&row)
                && (0..cols).contains(&col)
                && self.0[row as usize][col as usize] == b'#'
        };

        let mut trees = Vec::new();
        for row in 0..rows {
            for col in 0..cols {
                if self.0[row as usize][col as usize] == b'#' {
                    trees.push((row, col));
                }
            }
        }

        let mut count = 0;
        for (i, &corner1) in trees.iter().enumerate() {
            for &corner2 in &trees[i + 1..] {
                // Keep the same top-left -> down-and-right ordering
                if corner2.1 <= corner1.1 {
                    continue;
                }

                let diff = (corner2.0 - corner1.0, corner2.1 - corner1.1);
                let rot = (diff.1, -diff.0);

                let corner3 = (corner1.0 + rot.0, corner1.1 + rot.1);
                let corner4 = (corner2.0 + rot.0, corner2.1 + rot.1);

                if is_tree(corner3) && is_tree(corner4) {
                    count += 1;
                }
            }
        }

        Ok(count)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part_1_1() {
        let input = "\
#...#
.....
.....
.....
#...#";
        let data = Data::try_new(input).unwrap();
        let result = data.part_1().unwrap().to_string();
        assert_eq!(result, "1");
    }

    #[test]
    fn part_1_2() {
        let input = "\
.#..#
.....
.....
.#..#
.....";
        let data = Data::try_new(input).unwrap();
        let result = data.part_1().unwrap().to_string();
        assert_eq!(result, "1");
    }

    #[test]
    fn part_1_3() {
        let input = "\
.....
.....
.##..
.##..
.....";
        let data = Data::try_new(input).unwrap();
        let result = data.part_1().unwrap().to_string();
        assert_eq!(result, "1");
    }

    #[test]
    fn part_1_4() {
        let input = "\
#.###
.##.#
##.##
.#.#.
.##.#";
        let data = Data::try_new(input).unwrap();
        let result = data.part_1().unwrap().to_string();
        assert_eq!(result, "1");
    }

    #[test]
    fn part_1_5() {
        let input = "\
#..#
.##.
.##.
#..#";
        let data = Data::try_new(input).unwrap();
        let result = data.part_1().unwrap().to_string();
        assert_eq!(result, "2");
    }

    #[test]
    fn part_1_6() {
        let input = "\
#...#
.....
..#.#
.....
#.#.#";
        let data = Data::try_new(input).unwrap();
        let result = data.part_1().unwrap().to_string();
        assert_eq!(result, "2");
    }

    #[test]
    fn part_1_7() {
        let input = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        let data = Data::try_new(input).unwrap();
        let result = data.part_1().unwrap().to_string();
        assert_eq!(result, "2");
    }

    #[test]
    fn part_1_8() {
        let input = "\
.##..
.##.#
.....
#.##.
..##.";
        let data = Data::try_new(input).unwrap();
        let result = data.part_1().unwrap().to_string();
        assert_eq!(result, "2");
    }

    #[test]
    fn part_1_9() {
        let input = "\
#.#.#
.....
#.#.#
.....
#.#.#";
        let data = Data::try_new(input).unwrap();
        let result = data.part_1().unwrap().to_string();
        assert_eq!(result, "5");
    }

    #[test]
    fn part_1_10() {
        let input = "\
#####
#####
#####
#####
#####";
        let data = Data::try_new(input).unwrap();
        let result = data.part_1().unwrap().to_string();
        assert_eq!(result, "30");
    }

    #[test]
    fn part_2_1() {
        let input = "\
#...#
.....
.....
.....
#...#";
        let data = Data::try_new(input).unwrap();
        let result = data.part_2().unwrap().to_string();
        assert_eq!(result, "1");
    }

    #[test]
    fn part_2_2() {
        let input = "\
.#...
....#
.....
#....
...#.";
        let data = Data::try_new(input).unwrap();
        let result = data.part_2().unwrap().to_string();
        assert_eq!(result, "1");
    }

    #[test]
    fn part_2_3() {
        let input = "\
..#..
.....
#...#
.....
..#..";
        let data = Data::try_new(input).unwrap();
        let result = data.part_2().unwrap().to_string();
        assert_eq!(result, "1");
    }

    #[test]
    fn part_2_4() {
        let input = "\
....#..
.......
#......
.......
......#
.......
..#....";
        let data = Data::try_new(input).unwrap();
        let result = data.part_2().unwrap().to_string();
        assert_eq!(result, "1");
    }

    #[test]
    fn part_2_5() {
        let input = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        let data = Data::try_new(input).unwrap();
        let result = data.part_2().unwrap().to_string();
        assert_eq!(result, "6");
    }

    #[test]
    fn part_2_6() {
        let input = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
        let data = Data::try_new(input).unwrap();
        let result = data.part_2().unwrap().to_string();
        assert_eq!(result, "6");
    }

    #[test]
    fn part_2_7() {
        let input = "\
#.###
.##.#
##.##
.#.#.
.##.#";
        let data = Data::try_new(input).unwrap();
        let result = data.part_2().unwrap().to_string();
        assert_eq!(result, "5");
    }

    #[test]
    fn part_2_8() {
        let input = "\
#######
#######
#######
#######
#######
#######
#######";
        let data = Data::try_new(input).unwrap();
        let result = data.part_2().unwrap().to_string();
        assert_eq!(result, "196");
    }
}
