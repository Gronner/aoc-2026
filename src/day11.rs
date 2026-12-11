use std::str::FromStr;

use aoc_runner_derive::{aoc, aoc_generator};
use regex::regex;

type Range = (i64, i64);

#[aoc_generator(day11)]
fn parse(input: &str) -> Vec<Operation> {
    input
        .lines()
        .map(|line| Operation::from_str(line).unwrap())
        .collect()
}

#[derive(Debug, Clone, Copy)]
struct Operation {
    lhs: Operand,
    rhs: Operand,
    condition: Condition,
}

impl Operation {
    fn run(&self, acc: i64) -> i64 {
        if self.condition.check(acc) {
            match self.lhs {
                Operand::Num(n) => n - acc,
                Operand::Acc => acc + self.rhs.resolve(acc),
            }
        } else {
            acc
        }
    }

    fn reverse(&self, ranges: &[Range]) -> Vec<Range> {
        let inverted = ranges
            .iter()
            .map(|&(start, end)| match self.lhs {
                Operand::Acc => (start - self.rhs.resolve(0), end - self.rhs.resolve(0)),
                Operand::Num(n) => (n - end, n - start),
            })
            .collect::<Vec<_>>();
        let mut result = intersect(&inverted, self.condition.passing_range());

        result.extend(intersect(ranges, self.condition.failing_range()));

        merge(result)
    }
}

impl FromStr for Operation {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let re = regex!(
            r"acc = (?P<lhs>(?:acc)|(?:-?\d+)) (?P<operator>[+-]) (?P<rhs>(?:acc)|(?:-?\d+))(?: if acc (?P<condition>[<>] -?\d+))?"
        );
        let captured = re.captures(s).unwrap();

        let lhs = Operand::from_str(captured.name("lhs").unwrap().as_str())?;
        let rhs = Operand::from_str(captured.name("rhs").unwrap().as_str())?;
        let condition = Condition::from_str(
            captured
                .name("condition")
                .map(|con| con.as_str())
                .unwrap_or(""),
        )?;

        Ok(Self {
            lhs,
            rhs,
            condition,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Operand {
    Num(i64),
    Acc,
}

impl Operand {
    fn resolve(&self, acc: i64) -> i64 {
        match self {
            Operand::Num(n) => *n,
            Operand::Acc => acc,
        }
    }
}

impl FromStr for Operand {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "acc" {
            Ok(Self::Acc)
        } else {
            Ok(Self::Num(s.parse().unwrap()))
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Condition {
    Any,
    LessThan(i64),
    GreaterThan(i64),
}

impl Condition {
    fn check(&self, acc: i64) -> bool {
        match self {
            Condition::Any => true,
            Condition::LessThan(n) => acc < *n,
            Condition::GreaterThan(n) => acc > *n,
        }
    }

    fn passing_range(&self) -> Option<Range> {
        match self {
            Condition::Any => Some((i64::MIN, i64::MAX)),
            Condition::LessThan(n) => Some((i64::MIN, n - 1)),
            Condition::GreaterThan(n) => Some((n + 1, i64::MAX)),
        }
    }

    fn failing_range(&self) -> Option<Range> {
        match self {
            Condition::Any => None,
            Condition::LessThan(n) => Some((*n, i64::MAX)),
            Condition::GreaterThan(n) => Some((i64::MIN, *n)),
        }
    }
}

impl FromStr for Condition {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            return Ok(Self::Any);
        }
        let split = s.split_once(' ').unwrap();
        let num = split.1.parse().unwrap();
        if split.0 == "<" {
            Ok(Self::LessThan(num))
        } else {
            Ok(Self::GreaterThan(num))
        }
    }
}

#[aoc(day11, part1)]
fn part1(input: &[Operation]) -> i64 {
    input.iter().fold(2026, |acc, op| op.run(acc))
}

fn intersect(ranges: &[Range], cut: Option<Range>) -> Vec<Range> {
    let Some((cut_start, cut_end)) = cut else {
        return Vec::new();
    };

    ranges
        .iter()
        .map(|&(start, end)| (start.max(cut_start), end.min(cut_end)))
        .filter(|&(start, end)| start <= end)
        .collect()
}

fn merge(mut ranges: Vec<Range>) -> Vec<Range> {
    ranges.sort();

    let mut out: Vec<(i64, i64)> = Vec::new();

    for (start, end) in ranges {
        match out.last_mut() {
            Some(last) if start <= last.1.saturating_add(1) => last.1 = last.1.max(end),
            _ => out.push((start, end)),
        }
    }
    out
}

#[aoc(day11, part2)]
fn part2(input: &[Operation]) -> i64 {
    input
        .iter()
        .rev()
        .fold(vec![(2026, 2026)], |ranges, operation| {
            operation.reverse(&ranges)
        })
        .iter()
        .map(|&(start, end)| end - start + 1)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(&parse(
                "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359"
            )),
            3545
        );
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            part2(&parse(
                "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359"
            )),
            40
        );
    }
}
