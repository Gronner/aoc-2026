use std::{collections::HashMap, str::FromStr};

use aoc_runner_derive::{aoc, aoc_generator};
use regex::regex;
use z3::{
    SatResult, Solver,
    ast::{Bool, Real},
};

type Input1 = HashMap<String, Position>;
type Input2 = Vec<(String, Position)>;
#[aoc_generator(day7)]
fn parse(input: &str) -> (Input1, Input2) {
    (
        input
            .lines()
            .map(|line| {
                let (key, position) = line.split_once(' ').unwrap();
                (key.to_string(), Position::from_str(position).unwrap())
            })
            .collect(),
        input
            .lines()
            .map(|line| {
                let (key, position) = line.split_once(' ').unwrap();
                (key.to_string(), Position::from_str(position).unwrap())
            })
            .collect(),
    )
}

#[derive(Debug)]
enum Position {
    Point(isize, isize),
    Offset { delta: (isize, isize), off: String },
    Between(String, String),
}

impl FromStr for Position {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.contains("at") {
            let pos = regex!(r"is at (?P<x>\d+),(?P<y>\d+)");
            let captured = pos.captures(s).expect("Pos Regex not capturing");
            Ok(Position::Point(
                captured
                    .name("x")
                    .expect("x not found")
                    .as_str()
                    .parse()
                    .expect("x not a number"),
                captured
                    .name("y")
                    .expect("y not found")
                    .as_str()
                    .parse()
                    .expect("y not a number"),
            ))
        } else if s.contains("between") {
            let bet = regex!(r"is between (?P<left>\w+) and (?P<right>\w+)");
            let captured = bet.captures(s).expect("Between Regex not capturing");
            Ok(Self::Between(
                captured
                    .name("left")
                    .expect("Left not found")
                    .as_str()
                    .to_string(),
                captured
                    .name("right")
                    .expect("Right not found")
                    .as_str()
                    .to_string(),
            ))
        } else {
            let off = regex!(r"is (?P<dx>[+-]\d+),(?P<dy>[+-]\d+) from (?P<off>\w+)");
            let captured = off.captures(s).expect("Offset Regex not capturing");
            Ok(Self::Offset {
                delta: (
                    captured
                        .name("dx")
                        .expect("dx not found")
                        .as_str()
                        .parse()
                        .expect("dx not a number"),
                    captured
                        .name("dy")
                        .expect("dy not found")
                        .as_str()
                        .parse()
                        .expect("dy not a number"),
                ),
                off: captured
                    .name("off")
                    .expect("off not found")
                    .as_str()
                    .to_string(),
            })
        }
    }
}

fn recurse(pos: &str, map: &Input1) -> (isize, isize) {
    match &map[pos] {
        Position::Point(x, y) => (*x, *y),
        Position::Offset { delta, off } => {
            let off_pos = recurse(off, map);
            (off_pos.0 + delta.0, off_pos.1 + delta.1)
        }
        Position::Between(l, r) => {
            let l_pos = recurse(l, map);
            let r_pos = recurse(r, map);
            let delta = (l_pos.0 - r_pos.0, l_pos.1 - r_pos.1);

            (l_pos.0 - delta.0 / 2, l_pos.1 - delta.1 / 2)
        }
    }
}

#[aoc(day7, part1)]
fn part1(input: &(Input1, Input2)) -> String {
    let input = &input.0;
    const START: &str = "SHOVEL";
    let (x, y) = recurse(START, input);
    format!("{x},{y}")
}

#[aoc(day7, part2)]
fn part2(input: &(Input1, Input2)) -> String {
    let input = &input.1;
    let solver = Solver::new();

    let create_var = |name: &str, axis: char| Real::new_const(format!("{name}_{axis}"));

    for (key, pos) in input {
        for axis in ['x', 'y'] {
            let key_variable = create_var(key, axis);
            let pick = |t: (isize, isize)| if axis == 'x' { t.0 } else { t.1 } as i64;
            match pos {
                Position::Point(x, y) => {
                    solver.assert(key_variable.eq(Real::from_rational(pick((*x, *y)), 1)));
                }
                Position::Offset { delta, off } => {
                    solver.assert(
                        key_variable
                            .eq(create_var(off, axis) + Real::from_rational(pick(*delta), 1)),
                    );
                }
                Position::Between(l, r) => {
                    solver.assert((Real::from_rational(2, 1) * &key_variable).eq(create_var(
                        l, axis,
                    ) + create_var(
                        r, axis,
                    )));
                }
            }
        }
    }

    assert_eq!(solver.check(), SatResult::Sat);
    let model = solver.get_model().unwrap();
    let get = |axis| {
        model
            .eval(&create_var("X", axis), true)
            .unwrap()
            .as_rational()
            .unwrap()
    };

    let (x, y) = (get('x'), get('y'));

    solver.push();
    solver.assert(Bool::or(&[
        &create_var("X", 'x').eq(Real::from_rational(x.0, x.1)).not(),
        &(create_var("X", 'y').eq(Real::from_rational(y.0, y.1)).not()),
    ]));
    assert_eq!(
        solver.check(),
        SatResult::Unsat,
        "X is not uniquely determined"
    );
    let _ = solver.pop(1);

    format!("{},{}", x.0, y.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(&parse(
                "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"
            )),
            "10185,13797"
        );
    }

    #[ignore]
    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse("<EXAMPLE>")), "<RESULT>");
    }
}
