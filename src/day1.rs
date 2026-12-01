use itertools::Itertools;
use std::collections::HashMap;

use aoc_runner_derive::{aoc, aoc_generator};
#[aoc_generator(day1)]
fn parse(input: &str) -> Vec<u64> {
    input
        .lines()
        .map(|line| line.parse::<u64>().unwrap())
        .collect()
}

#[aoc(day1, part1)]
fn part1(input: &[u64]) -> u64 {
    input
        .iter()
        .fold(HashMap::new(), |mut acc, num| {
            acc.entry(num).and_modify(|val| *val += 1).or_insert(1);
            acc
        })
        .iter()
        .sorted_by(|a, b| a.1.cmp(b.1))
        .rev()
        .map(|(num, _)| **num)
        .take(3)
        .product()
}

#[aoc(day1, part2)]
fn part2(input: &[u64]) -> u64 {
    input
        .iter()
        .fold(HashMap::new(), |mut acc, num| {
            acc.entry(num).and_modify(|val| *val += 1).or_insert(1);
            acc
        })
        .iter()
        .sorted_by(|a, b| a.1.cmp(b.1))
        .map(|(num, _)| **num)
        .take(3)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(&parse(
                "57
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
76"
            )),
            186276
        );
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            part2(&parse(
                "57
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
76
"
            )),
            193050
        );
    }
}
