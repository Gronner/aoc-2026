use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

use aoc_runner_derive::{aoc, aoc_generator};
use pathfinding::{directed::dijkstra::dijkstra, grid::Grid};
type Position = (usize, usize);
type Delta = (isize, isize);
type Input = (Vec<Vec<Position>>, Vec<Vec<Position>>, Vec<Grid>);
#[aoc_generator(day10)]
fn parse(input: &str) -> Input {
    let starts = input
        .split("\n\n")
        .map(|region| {
            region
                .lines()
                .enumerate()
                .flat_map(|(row, line)| {
                    line.chars()
                        .enumerate()
                        .filter(|(_, c)| *c == '@')
                        .map(move |(col, _)| (col - 1, row - 1))
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let shelters = input
        .split("\n\n")
        .map(|region| {
            region
                .lines()
                .enumerate()
                .flat_map(|(row, line)| {
                    line.chars()
                        .enumerate()
                        .filter(|(_, c)| *c == 'S')
                        .map(move |(col, _)| (col - 1, row - 1))
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let grids = input
        .split("\n\n")
        .map(|region| {
            Grid::from_coordinates(
                &region
                    .lines()
                    .enumerate()
                    .flat_map(|(row, line)| {
                        line.chars()
                            .enumerate()
                            .filter(|(_, c)| ['.', 'S', '@'].contains(c))
                            .map(move |(col, _)| (col, row))
                    })
                    .collect::<Vec<Position>>(),
            )
            .unwrap()
        })
        .collect::<Vec<_>>();

    (starts, shelters, grids)
}

fn distance(start: Position, shelters: &[Position], region: &Grid) -> usize {
    dijkstra::<Position, usize, _, _, _>(
        &start,
        |p| {
            region
                .neighbours(*p)
                .iter()
                .map(|pos| (*pos, 1))
                .collect::<Vec<_>>()
        },
        |p| shelters.contains(p),
    )
    .unwrap()
    .1
}

#[aoc(day10, part1)]
fn part1(input: &Input) -> usize {
    let (starts, shelters, grids) = input.clone();

    let mut product = 1;
    for i in 0..starts.len() {
        let mut sum = 0;
        for &start in &starts[i] {
            sum += distance(start, &shelters[i], &grids[i])
        }
        product *= sum;
    }
    product
}
//                                        U       R       D         L
const DIRECTIONS: [(isize, isize); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

fn next_move(robot: Position, dir: Delta) -> Option<Position> {
    if let Some(new_x) = robot.0.checked_add_signed(dir.0)
        && let Some(new_y) = robot.1.checked_add_signed(dir.1)
    {
        Some((new_x, new_y))
    } else {
        None
    }
}

fn multi_a_star(starts: &[Position], shelters: &[Position], region: &Grid) -> usize {
    let mut seen = HashMap::from([(starts.to_vec(), 0)]);
    let mut queue = BinaryHeap::new();

    let cost = starts
        .iter()
        .map(|start| distance(*start, shelters, region))
        .max()
        .unwrap();
    queue.push((Reverse(cost), 0, starts.to_vec()));

    let mut moves = 0;
    while let Some((_, dist, currents)) = queue.pop() {
        if currents.iter().all(|current| shelters.contains(current)) {
            moves = dist;
            break;
        }

        DIRECTIONS
            .iter()
            .map(|delta| {
                currents
                    .iter()
                    .map(|pos| {
                        if let Some(new) = next_move(*pos, *delta)
                            && region.has_vertex(new)
                        {
                            new
                        } else {
                            *pos
                        }
                    })
                    .collect::<Vec<_>>()
            })
            .for_each(|new_positions| {
                if seen.contains_key(&new_positions) && seen[&new_positions] <= dist + 1 {
                    return;
                }
                seen.insert(new_positions.clone(), dist + 1);
                let shelter_distance = new_positions
                    .iter()
                    .map(|new_pos| distance(*new_pos, shelters, region))
                    .max()
                    .unwrap();
                queue.push((
                    Reverse(shelter_distance + dist + 1),
                    dist + 1,
                    new_positions,
                ));
            });
    }
    moves
}

#[aoc(day10, part2)]
fn part2(input: &Input) -> usize {
    let (starts, shelters, grids) = input.clone();

    let mut product = 1;
    for i in 0..starts.len() {
        product *= multi_a_star(&starts[i], &shelters[i], &grids[i]);
    }
    product
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(&parse(
                "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################"
            )),
            48384
        );
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            part2(&parse(
                "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
"
            )),
            21 * 16 * 34
        );
    }
}
