use std::str::FromStr;

use aoc_runner_derive::{aoc, aoc_generator};
use regex::regex;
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
    condition: fn(i64, Option<i64>) -> bool,
    comp_operand: Option<i64>,
}

impl Operation {
    fn run(&self, acc: i64) -> i64 {
        if (self.condition)(acc, self.comp_operand) {
            match self.lhs {
                Operand::Num(n) => n - acc,
                Operand::Acc => acc + self.rhs.resolve(acc),
            }
        } else {
            acc
        }
    }

    fn reverse(&self, acc: i64) -> Vec<i64> {
        let mut new_ids = Vec::new();
        let inverted = match self.lhs {
            Operand::Acc => acc - self.rhs.resolve(acc),
            Operand::Num(val) => val - acc,
        };
        if (self.condition)(inverted, self.comp_operand) {
            new_ids.push(inverted)
        }
        if !(self.condition)(acc, self.comp_operand) {
            new_ids.push(acc)
        }
        new_ids
    }
}

impl FromStr for Operation {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let re = regex!(
            r"acc = (?P<lhs>(?:acc)|(?:-?\d+)) [+-] (?P<rhs>(?:acc)|(?:-?\d+))(?: if acc (?P<comparator>[<>]) (?P<comp_operand>(?:acc)|(?:-?\d+)))?"
        );
        let captured = re.captures(s).unwrap();

        let lhs = Operand::from_str(captured.name("lhs").unwrap().as_str())?;
        let rhs = Operand::from_str(captured.name("rhs").unwrap().as_str())?;
        let comparator = captured.name("comparator").map(|comp| comp.as_str());
        let comp_operand = captured
            .name("comp_operand")
            .map(|comp_op| comp_op.as_str().parse::<i64>().unwrap());

        Ok(Self {
            lhs,
            rhs,
            condition: if let Some(op) = comparator {
                if op == ">" {
                    |acc, c_op| acc > c_op.unwrap()
                } else {
                    |acc, c_op| acc < c_op.unwrap()
                }
            } else {
                |_, _| true
            },
            comp_operand,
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

#[aoc(day11, part1)]
fn part1(input: &[Operation]) -> i64 {
    input.iter().fold(2026, |acc, op| op.run(acc))
}

#[aoc(day11, part2)]
fn part2(input: &[Operation]) -> usize {
    let mut operations = input.to_vec();
    let start = 2026;

    operations.reverse();

    let mut location_ids = vec![start];
    for operation in operations {
        let mut new_location_ids = Vec::new();
        for location_id in &location_ids {
            new_location_ids.extend(operation.reverse(*location_id));
        }
        location_ids = new_location_ids;
    }

    location_ids.len()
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
