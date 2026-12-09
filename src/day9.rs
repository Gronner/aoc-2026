use core::slice;
use std::{collections::HashSet, result};

use aoc_runner_derive::{aoc, aoc_generator};
use pathfinding::matrix::Matrix;

type Input = Matrix<char>;
type Position = (usize, usize);
type Delta = (isize, isize);
#[aoc_generator(day9)]
fn parse(input: &str) -> Input {
    let rows = input.lines().count();
    let columns = input.lines().next().unwrap().len();

    let mut pcb = Matrix::new(rows, columns, '.');

    for (row, connections) in input.lines().enumerate() {
        for (colum, connection) in connections
            .chars()
            .enumerate()
            .filter(|(_, con)| *con != '.')
        {
            *pcb.get_mut((row, colum)).unwrap() = connection;
        }
    }

    pcb
}

#[derive(Debug, PartialEq)]
enum ConnectionState {
    Free,
    Connected,
    Blocked,
}

const CONNECTIONS: [(char, [bool; 4]); 6] = [
    ('J', [true, true, false, false]),
    ('-', [true, false, true, false]),
    ('7', [true, false, false, true]),
    ('L', [false, true, true, false]),
    ('|', [false, true, false, true]),
    ('F', [false, false, true, true]),
];

fn determine_candidates(pos: Position, pcb: &Input) -> Vec<char> {
    let left = match pcb.in_direction(pos, (0, -1)).next() {
        Some(c) => match pcb.get(c).unwrap() {
            '-' | 'F' | 'L' => ConnectionState::Connected,
            '.' => ConnectionState::Free,
            _ => ConnectionState::Blocked,
        },
        None => ConnectionState::Blocked,
    };

    let above = match pcb.in_direction(pos, (-1, 0)).next() {
        Some(c) => match pcb.get(c).unwrap() {
            '|' | 'F' | '7' => ConnectionState::Connected,
            '.' => ConnectionState::Free,
            _ => ConnectionState::Blocked,
        },
        None => ConnectionState::Blocked,
    };

    let right = match pcb.in_direction(pos, (0, 1)).next() {
        Some(c) => match pcb.get(c).unwrap() {
            '-' | '7' | 'J' => ConnectionState::Connected,
            '.' => ConnectionState::Free,
            _ => ConnectionState::Blocked,
        },
        None => ConnectionState::Blocked,
    };

    let below = match pcb.in_direction(pos, (1, 0)).next() {
        Some(c) => match pcb.get(c).unwrap() {
            '|' | 'L' | 'J' => ConnectionState::Connected,
            '.' => ConnectionState::Free,
            _ => ConnectionState::Blocked,
        },
        None => ConnectionState::Blocked,
    };

    CONNECTIONS
        .iter()
        .filter(|(_, con_points)| {
            [&left, &above, &right, &below]
                .iter()
                .zip(con_points)
                .all(|(state, &used)| {
                    if used {
                        **state != ConnectionState::Blocked
                    } else {
                        **state != ConnectionState::Connected
                    }
                })
        })
        .map(|(con, _)| *con)
        .collect::<Vec<char>>()
}

fn determine_from_neighbours(input: &Input) -> Input {
    let mut pcb = input.clone();
    loop {
        let mut tmp_pcb = pcb.clone();

        for (pos, _) in pcb.items().filter(|(_, con)| **con == '.') {
            let candidates = determine_candidates(pos, &pcb);
            if candidates.len() == 1 {
                *tmp_pcb.get_mut(pos).unwrap() = candidates[0];
            }
        }

        if tmp_pcb == pcb {
            return tmp_pcb;
        }
        pcb = tmp_pcb.clone();
    }
}

fn propagate(pcb: &mut Input, mut queue: Vec<Position>, steps: &mut Vec<Position>) -> bool {
    while let Some(pos) = queue.pop() {
        let current = *pcb.get(pos).unwrap();
        if current == '#' {
            continue;
        }

        let candidates = determine_candidates(pos, pcb);

        if current == '.' {
            match candidates.len() {
                0 => return false,
                1 => {
                    *pcb.get_mut(pos).unwrap() = candidates[0];
                    steps.push(pos);
                    queue.extend(
                        [(-1, 0), (1, 0), (0, -1), (0, 1)]
                            .iter()
                            .filter_map(|d| pcb.in_direction(pos, *d).next()),
                    );
                }
                _ => {}
            }
        } else if !candidates.contains(&current) {
            // a fixed tile whose neighbours no longer allow it
            return false;
        }
    }
    true
}

fn compute_print_time(pcb: &Input) -> usize {
    pcb.items()
        .filter(|(_, con)| **con != '.' && **con != '#')
        .map(|((row, column), con)| {
            let base_print_time = match con {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                c => panic!("Unkown connection: {c}"),
            };
            base_print_time * (1 + row + column * 1000)
        })
        .sum()
}

#[aoc(day9, part1)]
fn part1(input: &Input) -> usize {
    compute_print_time(&determine_from_neighbours(input))
}

fn ends(connector: char) -> [Delta; 2] {
    match connector {
        '|' => [(-1, 0), (1, 0)],
        '-' => [(0, -1), (0, 1)],
        'F' => [(0, 1), (1, 0)],
        '7' => [(0, -1), (1, 0)],
        'L' => [(-1, 0), (0, 1)],
        'J' => [(-1, 0), (0, -1)],
        c => panic!("Unkown connector: {c}"),
    }
}

fn compatible(pcb: &Input, a: Position, b: Position) -> bool {
    match *pcb.get(a).unwrap() {
        '#' => false,
        '.' => true,
        c => ends(c)
            .iter()
            .any(|delta| pcb.in_direction(a, *delta).next() == Some(b)),
    }
}

// Eliminate Deadends
fn is_possible(target: Position, steps: &HashSet<Position>, pcb: &Input) -> bool {
    steps.contains(&target)
        || match *pcb.get(target).unwrap() {
            '#' => true,
            '.' => {
                [(-1, 0), (1, 0), (0, -1), (0, 1)]
                    .iter()
                    .filter_map(|delta| pcb.in_direction(target, *delta).next())
                    .filter(|next| compatible(pcb, *next, target))
                    .count()
                    >= 2
            }
            con => ends(con).iter().all(|delta| {
                pcb.in_direction(target, *delta)
                    .next()
                    .is_some_and(|next| compatible(pcb, next, target))
            }),
        }
}

/// Treats the problem as a hamiltonian cycle problem
fn fill_gaps(
    pos: Position,
    prev: Position,
    steps: &mut HashSet<Position>,
    pcb: &mut Input,
) -> Option<Input> {
    let unchanged = *pcb.get(pos).unwrap();
    const CONNECTORS: [char; 6] = ['|', '-', 'F', '7', 'L', 'J'];
    let current_connector_candidates = match unchanged {
        // if pos is # backtrack
        '#' => return None,
        // if pos i . find a connector fitting to the previous steps[-1]
        '.' => CONNECTORS.as_slice(),
        // if pos is fixed connector, move to following end and suggest possible follow up
        // connectors
        _ => slice::from_ref(&unchanged),
    };

    for &connector in current_connector_candidates {
        let new_connections = ends(connector).map(|delta| pcb.in_direction(pos, delta).next());

        if !new_connections.contains(&Some(prev)) {
            continue;
        }

        let Some(next) = new_connections
            .iter()
            .find(|con| **con != Some(prev))
            .copied()
            .flatten()
        else {
            continue;
        };

        if next == (0, 0) {
            let start_connector = *pcb.get((0, 0)).unwrap();
            if ends(start_connector)
                .iter()
                .any(|delta| pcb.in_direction((0, 0), *delta).next() == Some(pos))
                && steps.len() + 1 == pcb.values().filter(|c| **c != '#').count()
            {
                *pcb.get_mut(pos).unwrap() = connector;
                let solution = pcb.clone();
                *pcb.get_mut(pos).unwrap() = unchanged;
                return Some(solution);
            }
            continue;
        }

        if steps.contains(&next) {
            continue;
        }

        *pcb.get_mut(pos).unwrap() = connector;
        steps.insert(pos);

        // Faster but still too slow
        // let viable = [(-1, 0), (1, 0), (0, -1), (0, 1)]
        //     .iter()
        //     .filter_map(|delta| pcb.in_direction(pos, *delta).next())
        //     .all(|n| is_possible(n, steps, pcb));
        //
        // let result = if viable {
        //     fill_gaps(next, pos, steps, pcb)
        // } else {
        //     None
        // };
        //

        // Even faster but still too slow
        let mut trail = Vec::new();
        let queue = [(-1, 0), (1, 0), (0, -1), (0, 1)]
            .iter()
            .filter_map(|delta| pcb.in_direction(pos, *delta).next())
            .collect();

        let result = if propagate(pcb, queue, &mut trail) {
            fill_gaps(next, pos, steps, pcb)
        } else {
            None
        };

        for pos in trail {
            *pcb.get_mut(pos).unwrap() = '.'
        }

        steps.remove(&pos);
        *pcb.get_mut(pos).unwrap() = unchanged;

        if result.is_some() {
            return result;
        }
    }
    None
}

#[aoc(day9, part2)]
fn part2(input: &Input) -> usize {
    compute_print_time(
        &fill_gaps(
            (0, 1),
            (0, 0),
            &mut HashSet::from([(0, 0)]),
            &mut determine_from_neighbours(input),
        )
        .unwrap(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(&parse(
                "...#..
......
F...F.
L..7..
......
...#.."
            )),
            290521
        );
    }

    #[test]
    fn part1_example2() {
        assert_eq!(
            part1(&parse(
                "F-7
|#|
L-J"
            )),
            50104
        );
    }

    #[test]
    fn part1_example3() {
        assert_eq!(
            part1(&parse(
                "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
.........."
            )),
            1853455
        );
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            part2(&parse(
                "F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ"
            )),
            662985
        );
    }

    #[test]
    fn part2_example2() {
        assert_eq!(
            part2(&parse(
                "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
.........."
            )),
            2663193
        );
    }
}

