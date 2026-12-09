use core::slice;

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

/// Perform determine from neighbours but with backtracking to speed up solution identification
fn propagate(pcb: &mut Input, mut queue: Vec<Position>, trail: &mut Vec<Position>) -> bool {
    while let Some(pos) = queue.pop() {
        let current = *pcb.get(pos).unwrap();
        if current == '#' {
            continue;
        }

        let candidates = determine_candidates(pos, pcb);

        if current == '.' {
            match candidates.len() {
                // This propagation can't work
                0 => return false,
                // Fixed candidate
                1 => {
                    *pcb.get_mut(pos).unwrap() = candidates[0];
                    trail.push(pos);
                    queue.extend(
                        [(-1, 0), (1, 0), (0, -1), (0, 1)]
                            .iter()
                            .filter_map(|d| pcb.in_direction(pos, *d).next()),
                    );
                }
                _ => {}
            }
        } else if !candidates.contains(&current) {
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

/// Replaces HashSet and other state keeping structures to improve speed
struct Search {
    columns: usize,
    total: usize,
    visited: Vec<bool>,
    visited_count: usize,
    stamps: Vec<u32>,
    stamp: u32,
    stack: Vec<Position>,
}

impl Search {
    fn new(pcb: &Input, total: usize) -> Self {
        Self {
            columns: pcb.columns,
            total,
            visited: vec![false; pcb.rows * pcb.columns],
            visited_count: 0,
            stamps: vec![0; pcb.rows * pcb.columns],
            stamp: 0,
            stack: Vec::new(),
        }
    }

    fn index(&self, pos: Position) -> usize {
        pos.0 * self.columns + pos.1
    }

    fn visit(&mut self, pos: Position) {
        let i = self.index(pos);
        self.visited[i] = true;
        self.visited_count += 1;
    }

    fn unvisit(&mut self, pos: Position) {
        let i = self.index(pos);
        self.visited[i] = false;
        self.visited_count -= 1;
    }

    fn is_visited(&self, pos: Position) -> bool {
        self.visited[self.index(pos)]
    }

    /// Flood fill to check if all unfilled tiles are still reachable
    fn all_reachable(&mut self, from: Position, pcb: &Input) -> bool {
        self.stamp += 1;
        let stamp = self.stamp;
        let mut reached = 1;
        let i = self.index(from);
        self.stamps[i] = stamp;
        self.stack.clear();
        self.stack.push(from);

        while let Some(cur) = self.stack.pop() {
            for delta in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let Some(n) = pcb.in_direction(cur, delta).next() else {
                    continue;
                };
                let next_idx = self.index(n);
                if self.visited[next_idx] || self.stamps[next_idx] == stamp {
                    continue;
                }
                if compatible(pcb, cur, n) && compatible(pcb, n, cur) {
                    self.stamps[next_idx] = stamp;
                    reached += 1;
                    self.stack.push(n);
                }
            }
        }

        reached == self.total - self.visited_count
    }
}

/// Treats the problem as a hamiltonian cycle problem
fn fill_gaps(pos: Position, prev: Position, search: &mut Search, pcb: &mut Input) -> Option<Input> {
    let unchanged = *pcb.get(pos).unwrap();
    const CONNECTORS: [char; 6] = ['|', '-', 'F', '7', 'L', 'J'];
    let current_connector_candidates = match unchanged {
        '#' => return None,
        '.' => CONNECTORS.as_slice(),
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
                && search.visited_count + 1 == search.total
            {
                *pcb.get_mut(pos).unwrap() = connector;
                let solution = pcb.clone();
                *pcb.get_mut(pos).unwrap() = unchanged;
                return Some(solution);
            }
            continue;
        }

        if search.is_visited(next) {
            continue;
        }

        *pcb.get_mut(pos).unwrap() = connector;
        search.visit(pos);

        // Even faster but still too slow
        let mut trail = Vec::new();
        let queue = [(-1, 0), (1, 0), (0, -1), (0, 1)]
            .iter()
            .filter_map(|delta| pcb.in_direction(pos, *delta).next())
            .collect();

        // Prune search space by guessing using part 1 and checking if all uncovered tiles can still be reached
        let result = if propagate(pcb, queue, &mut trail) && search.all_reachable(next, pcb) {
            fill_gaps(next, pos, search, pcb)
        } else {
            None
        };

        for pos in trail {
            *pcb.get_mut(pos).unwrap() = '.'
        }

        search.unvisit(pos);
        *pcb.get_mut(pos).unwrap() = unchanged;

        if result.is_some() {
            return result;
        }
    }
    None
}

#[aoc(day9, part2)]
fn part2(input: &Input) -> usize {
    let mut pcb = determine_from_neighbours(input);
    let total = pcb.values().filter(|c| **c != '#').count();
    let mut search = Search::new(&pcb, total);
    search.visit((0, 0));
    compute_print_time(&fill_gaps((0, 1), (0, 0), &mut search, &mut pcb).unwrap())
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
