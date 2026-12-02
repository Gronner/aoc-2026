use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
#[aoc_generator(day2)]
fn parse(input: &str) -> Vec<char> {
    input.chars().collect()
}

#[aoc(day2, part1)]
fn part1(input: &[char]) -> usize {
    let mut map = ['r', 'o', 'y', 'g', 'b', 'v'].into_iter().cycle();

    let mut _curr = map.next();
    assert!(_curr.unwrap() == 'r');

    let mut traveled = 0;

    for inst in input {
        while let Some(pos) = map.next()
            && pos != *inst
        {
            traveled += 1;
        }
        traveled += 1;
    }

    traveled
}

#[aoc(day2, part2)]
fn part2(input: &[char]) -> usize {
    let sorted = input
        .iter()
        .sorted_by(|a, b| part1(&[**a]).cmp(&part1(&[**b])))
        .rev()
        .copied()
        .collect::<Vec<_>>();

    part1(&sorted)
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
