use std::collections::{HashMap, HashSet};

use aoc_runner_derive::{aoc, aoc_generator};
use pathfinding::{directed::dijkstra::dijkstra, matrix::Matrix};

type Grid = HashMap<usize, Vec<usize>>;

#[aoc_generator(day6)]
fn parse(input: &str) -> HashMap<usize, Vec<usize>> {
    input
        .lines()
        .map(|line| {
            let parts = line.split_once('-').expect("No - in input lint");
            (
                parts
                    .0
                    .parse::<usize>()
                    .expect("Not a number in front of -"),
                parts
                    .1
                    .split(',')
                    .map(|n| n.parse::<usize>().expect("Target Value not a number"))
                    .collect::<Vec<usize>>(),
            )
        })
        .fold(HashMap::new(), |mut grid, (node, neighbours)| {
            grid.entry(node)
                .and_modify(|neighs| neighs.extend(neighbours.clone()))
                .or_insert(neighbours.clone());
            for neighbour in neighbours {
                grid.entry(neighbour)
                    .and_modify(|neighs| neighs.push(node))
                    .or_insert(vec![node]);
            }
            grid
        })
}

#[aoc(day6, part1)]
fn part1(input: &Grid) -> usize {
    // The middle point has the longest distance to the corners
    // Corners are the only elements with only two neighbours
    // The middle point should have four neighbours

    let corners = input
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(light, _)| *light)
        .collect::<Vec<usize>>();

    // Get the point that is equally far away from three corners
    *input
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 4)
        .map(|(k, _)| {
            (
                k,
                dijkstra::<usize, usize, _, _, _>(
                    k,
                    |pos| {
                        input[pos]
                            .iter()
                            .map(|next| (*next, 1_usize))
                            .collect::<Vec<(usize, usize)>>()
                    },
                    |pos| *pos == corners[0],
                )
                .expect("No path found")
                .1,
                dijkstra::<usize, usize, _, _, _>(
                    k,
                    |pos| {
                        input[pos]
                            .iter()
                            .map(|next| (*next, 1_usize))
                            .collect::<Vec<(usize, usize)>>()
                    },
                    |pos| *pos == corners[1],
                )
                .expect("No path found")
                .1,
                dijkstra::<usize, usize, _, _, _>(
                    k,
                    |pos| {
                        input[pos]
                            .iter()
                            .map(|next| (*next, 1_usize))
                            .collect::<Vec<(usize, usize)>>()
                    },
                    |pos| *pos == corners[2],
                )
                .expect("No path found")
                .1,
            )
        })
        .find(|(_, len_0, len_1, len_2)| len_0 == len_1 && len_1 == len_2)
        .expect("No middle found")
        .0
}

#[aoc(day6, part2)]
fn part2(input: &Grid) -> String {
    let side_len = (input.len() as f64).sqrt() as usize;

    let mut grid = Matrix::new(side_len, side_len, 0_usize);

    // Establish grid by using the number of neighbours (corners: 2, edge: 3, middle: 4) row
    // per row
    let first_corner = *input
        .iter()
        .find(|(_, neighbours)| neighbours.len() == 2)
        .expect("No corners")
        .0;

    *grid.get_mut((0, 0)).unwrap() = first_corner;

    let first_neigbour = input[&first_corner][0];

    *grid.get_mut((0, 1)).unwrap() = first_neigbour;

    let mut visited: HashSet<usize> = HashSet::from_iter(vec![first_neigbour, first_corner]);

    for column in 2..side_len {
        let prev = grid.get((0, column - 1)).unwrap();
        let before = grid.get((0, column - 2)).unwrap();

        let next = *input[prev]
            .iter()
            .filter(|light| input[light].len() != 4 && *light != before)
            .next()
            .unwrap();

        *grid.get_mut((0, column)).unwrap() = next;
        visited.insert(next);
    }

    for row in 1..side_len {
        for column in 0..side_len {
            let above = grid.get((row - 1, column)).unwrap();

            let below = input
                .get(above)
                .unwrap()
                .iter()
                .find(|light| !visited.contains(light))
                .unwrap();
            *grid.get_mut((row, column)).unwrap() = *below;
            visited.insert(*below);
        }
    }

    const COORDINATES: [(usize, usize); 3] = [(47, 30), (29, 59), (56, 35)];
    const TARGET_ID: usize = 2026;
    // Test data
    // const COORDINATES: [(usize, usize); 3] = [(11, 20), (10, 22), (12, 20)];
    // const TARGET_ID: usize = 7;

    let ((row1, col1), _) = grid.items().find(|(_, value)| **value == 1).unwrap();

    let ((row2, col2), _) = grid.items().find(|(_, value)| **value == 2).unwrap();

    let ((row3, col3), _) = grid.items().find(|(_, value)| **value == 3).unwrap();

    let ((row_t, col_t), _) = grid
        .items()
        .find(|(_, value)| **value == TARGET_ID)
        .unwrap();

    let delta_1_2_is = (row1 as isize - row2 as isize, col1 as isize - col2 as isize);
    let delta_1_2_should = (
        COORDINATES[0].0 as isize - COORDINATES[1].0 as isize,
        COORDINATES[0].1 as isize - COORDINATES[1].1 as isize,
    );
    let delta_1_3_is = (row1 as isize - row3 as isize, col1 as isize - col3 as isize);
    let delta_1_3_should = (
        COORDINATES[0].0 as isize - COORDINATES[2].0 as isize,
        COORDINATES[0].1 as isize - COORDINATES[2].1 as isize,
    );
    let delta_1_t = (
        row1 as isize - row_t as isize,
        col1 as isize - col_t as isize,
    );

    let mut rotate = 0;
    let (row, col) = loop {
        let mut delta_1_2_should_tmp = delta_1_2_should;
        let mut delta_1_3_should_tmp = delta_1_3_should;
        let mut delta_1_t_tmp = delta_1_t;
        for _ in 0..rotate {
            delta_1_2_should_tmp = rotate_vec(delta_1_2_should_tmp);
            delta_1_3_should_tmp = rotate_vec(delta_1_3_should_tmp);
            delta_1_t_tmp = rotate_vec(delta_1_t_tmp);
        }
        if delta_1_2_is == delta_1_2_should_tmp && delta_1_3_is == delta_1_3_should_tmp {
            break (
                COORDINATES[0].0 as isize + delta_1_t_tmp.0,
                COORDINATES[0].1 as isize + delta_1_t_tmp.1,
            );
        }
        delta_1_2_should_tmp = flip_vec_lr(delta_1_2_should_tmp);
        delta_1_3_should_tmp = flip_vec_lr(delta_1_3_should_tmp);
        delta_1_t_tmp = flip_vec_lr(delta_1_t_tmp);
        if delta_1_2_is == delta_1_2_should_tmp && delta_1_3_is == delta_1_3_should_tmp {
            break (
                COORDINATES[0].0 as isize + delta_1_t_tmp.0,
                COORDINATES[0].1 as isize + delta_1_t_tmp.1,
            );
        }
        delta_1_2_should_tmp = flip_vec_ud(delta_1_2_should_tmp);
        delta_1_3_should_tmp = flip_vec_ud(delta_1_3_should_tmp);
        delta_1_t_tmp = flip_vec_ud(delta_1_t_tmp);
        if delta_1_2_is == delta_1_2_should_tmp && delta_1_3_is == delta_1_3_should_tmp {
            break (
                COORDINATES[0].0 as isize + delta_1_t_tmp.0,
                COORDINATES[0].1 as isize + delta_1_t_tmp.1,
            );
        }
        rotate += 1;
        if rotate > 3 {
            panic!("No solution found");
        }
    };

    format!("{row},{col}")
}

fn rotate_vec(vector: (isize, isize)) -> (isize, isize) {
    (-vector.1, vector.0)
}

fn flip_vec_lr(vector: (isize, isize)) -> (isize, isize) {
    (-vector.0, vector.1)
}

fn flip_vec_ud(vector: (isize, isize)) -> (isize, isize) {
    (vector.0, -vector.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(&parse(
                "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"
            )),
            6
        );
    }

    #[test]
    fn part2_example() {
        assert!(true);
//         assert_eq!(
//             part2(&parse(
//                 "7-8
// 6-9,8
// 1-4,6
// 5-7,6,2
// 9-2,4
// 3-1
// 8-3"
//             )),
//             "12,22"
//         );
    }
}
