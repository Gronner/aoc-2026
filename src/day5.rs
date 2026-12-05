use std::{collections::HashSet, fmt::Display, str::FromStr};

use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
#[aoc_generator(day5)]
fn parse(input: &str) -> Vec<Button> {
    input
        .split(' ')
        .map(|button| Button::from_str(button).unwrap())
        .collect()
}

#[derive(Clone, Copy, Debug)]
enum Button {
    Num(u64),
    Mul(u64),
    Div(u64),
    Replace(char, char),
    Oct,
    Backspace,
}

impl Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Button::Num(n) => format!("[{n}]"),
                Button::Mul(n) => format!("[*{n}]"),
                Button::Div(n) => format!("[/{n}]"),
                Button::Replace(f, t) => format!("[{f}->{t}]"),
                Button::Oct => String::from("[oct]"),
                Button::Backspace => String::from("[bksp]"),
            }
        )
    }
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "[bksp]" {
            Ok(Self::Backspace)
        } else if s == "[oct]" {
            Ok(Self::Oct)
        } else if s.contains('*') {
            let num = s
                .chars()
                .nth(2)
                .ok_or(format!("No multiplier found in {s}"))?
                .to_digit(10)
                .ok_or(format!("Multiplier value not a number: {s}"))?;
            Ok(Self::Mul(num as u64))
        } else if s.contains('/') {
            let num = s
                .chars()
                .nth(2)
                .ok_or(format!("No divisor found in {s}"))?
                .to_digit(10)
                .ok_or(format!("Division value not a number: {s}"))?;
            Ok(Self::Div(num as u64))
        } else if s.contains("->") {
            let from = s
                .chars()
                .nth(1)
                .ok_or(format!("No from value found in Replacer: {s}"))?;
            let to = s
                .chars()
                .nth(4)
                .ok_or(format!("No from value found in Replacer: {s}"))?;
            Ok(Self::Replace(from, to))
        } else if s.len() == 3 {
            let num = s
                .chars()
                .nth(1)
                .ok_or(format!("No number found in {s}"))?
                .to_digit(10)
                .ok_or(format!("Number value not a number: {s}"))?;
            Ok(Self::Num(num as u64))
        } else {
            Err(format!("Not a button: {s}"))
        }
    }
}

fn dec_to_oct(mut n: u64) -> u64 {
    if n == 0 {
        return n;
    }

    let mut result = 0;
    let mut position = 1;
    while n > 0 {
        result += n % 8 * position;
        n /= 8;
        position *= 10;
    }

    result
}

impl Button {
    fn execute(&self, display: u64) -> u64 {
        match self {
            Button::Num(n) => {
                if display == 0 {
                    *n
                } else {
                    display * 10 + n
                }
            }
            Button::Mul(n) => display * n,
            Button::Div(n) => display / n,
            Button::Replace(from, to) => display
                .to_string()
                .replace(*from, &to.to_string())
                .parse()
                .unwrap(),
            Button::Oct => dec_to_oct(display),
            Button::Backspace => display / 10,
        }
    }
}

#[aoc(day5, part1)]
fn part1(input: &[Button]) -> u64 {
    let mut result: HashSet<u64> = HashSet::new();
    for i in 1..=3 {
        result.extend(
            &(0..i)
                .map(|_| input.iter())
                .multi_cartesian_product()
                .map(|buttons| buttons.iter().fold(0, |acc, button| button.execute(acc)))
                .filter(|n| *n != 0)
                .collect::<HashSet<u64>>(),
        );
    }
    result.iter().sum()
}

#[aoc(day5, part2)]
fn part2(input: &[Button]) -> u64 {
    let mut displays = HashSet::new();
    let mut stack = vec![0_u64];

    while let Some(display) = stack.pop() {
        if !displays.insert(display) {
            continue;
        }

        for button in input {
            let result = button.execute(display);
            // Ignore NOP operations
            if result <= 9999 && result != display {
                stack.push(result);
            }
        }
    }
    displays.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse("[9] [*9] [/2] [1->9] [oct] [bksp]")), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse("[9] [*9] [/2] [1->9] [oct] [bksp]")), 35332647);
    }
}
