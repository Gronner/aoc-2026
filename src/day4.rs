use std::{iter, str::FromStr};

use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
#[aoc_generator(day4)]
fn parse(input: &str) -> Vec<String> {
    input.lines()
        .map(|line| line.to_owned())
    .collect()
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Any,
}

#[aoc(day4, part1)]
fn part1(input: &[String]) -> usize {
    let mut max_inst_total: usize = 0;
    for barcode in input {
        let length = barcode.len();
        let mut max_inst = 1;
        if barcode.chars().all(|c| c == '?') 
            || barcode.chars().filter(|c| *c != '?').count() == 1 {
            max_inst_total += 1;
        } else if barcode.contains('?') {
            let mut longest_suffix = String::with_capacity(length);
            while max_inst < length {
                longest_suffix.push(barcode.chars().nth(max_inst - 1).unwrap());
                if iter::repeat(&longest_suffix).take(length / max_inst + 1).join("").starts_with(barcode) {
                    max_inst_total += max_inst;
                    break;
                }
                max_inst += 1;
            }
        } else {
            let length = barcode.len();
            let mut max_inst = 1;
            let mut longest_suffix = String::with_capacity(length);
            while max_inst < length {
                longest_suffix.push(barcode.chars().nth(max_inst - 1).unwrap());
                if iter::repeat(&longest_suffix).take(length / max_inst + 1).join("").starts_with(barcode) {
                    max_inst_total += max_inst;
                    break;
                }
                max_inst += 1;
            }
        }
    }
    max_inst_total
}

#[aoc(day4, part2)]
fn part2(input: &[String]) -> usize {
    todo!()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse("rgbrgbrgbr")), 3);
    }

    #[test]
    fn part1_example2() {
        assert_eq!(part1(&parse("?rv")), 2);
    }

    #[test]
    fn part1_example3() {
        assert_eq!(part1(&parse("o??v???y")), 5);
    }

    #[test]
    fn part1_example4() {
        assert_eq!(part1(&parse("??bg?v??")), 4);
    }

    #[test]
    fn part1_example5() {
        assert_eq!(part1(&parse("??b?????")), 1);
    }

    #[test]
    fn part1_example6() {
        assert_eq!(part1(&parse("???")), 1);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse("<EXAMPLE>")), 0);
    }
}
