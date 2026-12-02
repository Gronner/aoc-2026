use std::{collections::HashMap, iter::once};

use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

use crate::utils::counter::Counter;

#[aoc_generator(day2)]
fn parse(input: &str) -> Vec<usize> {
    input
        .chars()
        .map(|inst| {
            PATTERN
                .iter()
                .position(|pos| inst == *pos)
                .expect("Unknown instruction found")
        })
        .collect()
}

const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn cost(cur: usize, next: usize) -> usize {
    (next + 6 - cur - 1) % 6 + 1
}

#[aoc(day2, part1)]
fn part1(input: &[usize]) -> usize {
    once(&0)
        .chain(input)
        .tuple_windows()
        .map(|(cur, next)| cost(*cur, *next))
        .sum()
}

#[aoc(day2, part2)]
fn part2(input: &[usize]) -> usize {
    let occurence = once(&0).chain(input.iter()).collect::<Counter<_>>();
    let switch_cost = PATTERN
        .iter()
        .enumerate()
        .map(|(pos, _)| (pos, cost(0, pos)))
        .collect::<HashMap<_, _>>();

    let switch_cost: usize = occurence
        .keys()
        .sorted_by(|a, b| switch_cost[a].cmp(&switch_cost[b]))
        .rev()
        .tuple_windows()
        .map(|(cur, next)| cost(**cur, **next))
        .sum();
    let repeat_cost: usize = occurence.counts().map(|count| (count - 1) * 6).sum();

    switch_cost + repeat_cost
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse("obbvb")), 16);
    }
    #[test]
    fn part1_example1() {
        assert_eq!(part1(&parse("roygbv")), 11);
    }
    #[test]
    fn part1_example2() {
        assert_eq!(part1(&parse("vbgyor")), 30);
    }
    #[test]
    fn part1_example3() {
        assert_eq!(part1(&parse("vvvvvv")), 35);
    }
    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse("rybryb")), 32);
    }
    #[test]
    fn part2_example1() {
        assert_eq!(part2(&parse("vrvbvg")), 33);
    }
    #[test]
    fn part2_example2() {
        assert_eq!(part2(&parse("groovyyoyo")), 55);
    }
    #[test]
    fn part2_example3() {
        assert_eq!(part2(&parse("roygbvroygbvroygbv")), 103);
    }
}
