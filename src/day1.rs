use aoc_runner_derive::{aoc, aoc_generator};

use crate::utils::counter::Counter;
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
        .collect::<Counter<_>>()
        .max_n(3)
        .map(|(num, _)| **num)
        .product()
}

#[aoc(day1, part2)]
fn part2(input: &[u64]) -> u64 {
    input
        .iter()
        .collect::<Counter<_>>()
        .min_n(3)
        .map(|(num, _)| **num)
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
