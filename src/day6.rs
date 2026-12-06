use std::collections::{HashMap, HashSet};

use aoc_runner_derive::{aoc, aoc_generator};
use pathfinding::matrix::Matrix;

#[aoc_generator(day6)]
fn parse(input: &str) -> Matrix<usize> {
    let bidir_map = input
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
            for &neighbour in &neighbours {
                grid.entry(neighbour)
                    .or_insert_with(HashSet::new)
                    .insert(node);
            }

            grid.entry(node)
                .or_insert_with(HashSet::new)
                .extend(neighbours);
            grid
        });

    let side_len = (bidir_map.len() as f64).sqrt() as usize;
    let mut grid = Matrix::new(side_len, side_len, 0_usize);

    // Establish grid by using the number of neighbours (corners: 2, edge: 3, middle: 4) row
    // per row
    let first_corner = *bidir_map
        .iter()
        .find(|(_, neighbours)| neighbours.len() == 2)
        .expect("No corners")
        .0;
    *grid.get_mut((0, 0)).unwrap() = first_corner;
    let first_neigbour = *bidir_map[&first_corner].iter().next().unwrap();
    *grid.get_mut((0, 1)).unwrap() = first_neigbour;

    let mut visited: HashSet<usize> = HashSet::from([first_neigbour, first_corner]);

    for column in 2..side_len {
        let prev = grid.get((0, column - 1)).unwrap();
        let before = grid.get((0, column - 2)).unwrap();

        let next = *bidir_map[prev]
            .iter()
            .find(|light| bidir_map[light].len() != 4 && *light != before)
            .unwrap();

        *grid.get_mut((0, column)).unwrap() = next;
        visited.insert(next);
    }

    for row in 1..side_len {
        for column in 0..side_len {
            let above = grid.get((row - 1, column)).unwrap();

            let below = bidir_map
                .get(above)
                .unwrap()
                .iter()
                .find(|light| !visited.contains(light))
                .unwrap();
            *grid.get_mut((row, column)).unwrap() = *below;
            visited.insert(*below);
        }
    }

    grid
}

#[aoc(day6, part1)]
fn part1(input: &Matrix<usize>) -> usize {
    *input.get((input.rows / 2, input.columns / 2)).unwrap()
}

#[aoc(day6, part2)]
fn part2(input: &Matrix<usize>) -> String {
    const COORDINATES: [(usize, usize); 3] = [(47, 30), (29, 59), (56, 35)];
    const TARGET_ID: usize = 2026;
    // Test data
    // const COORDINATES: [(usize, usize); 3] = [(11, 20), (10, 22), (12, 20)];
    // const TARGET_ID: usize = 7;

    let ((row1, col1), _) = input.items().find(|(_, value)| **value == 1).unwrap();

    let ((row2, col2), _) = input.items().find(|(_, value)| **value == 2).unwrap();

    let ((row3, col3), _) = input.items().find(|(_, value)| **value == 3).unwrap();

    let ((row_t, col_t), _) = input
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
        row_t as isize - row1 as isize,
        col_t as isize - col1 as isize,
    );

    let mut result = None;
    'outer: for flip in [false, true] {
        for rotate in 0..4 {
            let transformed_1_2 = transform_vec(delta_1_2_should, rotate, flip);
            let transformed_1_3 = transform_vec(delta_1_3_should, rotate, flip);

            if transformed_1_2 == delta_1_2_is && transformed_1_3 == delta_1_3_is {
                result = Some(inverse_transform_vec(delta_1_t, rotate, flip));
                break 'outer;
            }
        }
    }

    let (row, col) = (
        COORDINATES[0].0 as isize + result.unwrap().0,
        COORDINATES[0].1 as isize + result.unwrap().1,
    );
    format!("{row},{col}")
}

fn transform_vec(mut vector: (isize, isize), rotate: usize, flip: bool) -> (isize, isize) {
    if flip {
        vector = flip_vec_lr(vector);
    }

    for _ in 0..rotate {
        vector = rotate_vec(vector);
    }

    vector
}

fn inverse_transform_vec(vector: (isize, isize), rotate: usize, flip: bool) -> (isize, isize) {
    if flip {
        transform_vec(vector, rotate, flip)
    } else {
        transform_vec(vector, (4 - rotate) % 4, flip)
    }
}

fn rotate_vec(vector: (isize, isize)) -> (isize, isize) {
    (-vector.1, vector.0)
}

fn flip_vec_lr(vector: (isize, isize)) -> (isize, isize) {
    (-vector.0, vector.1)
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

    #[ignore]
    #[test]
    fn part2_example() {
        assert_eq!(
            part2(&parse(
                "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"
            )),
            "12,22"
        );
    }
}
