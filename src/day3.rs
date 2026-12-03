use std::collections::HashSet;

use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

type Point = (usize, usize);
type Input = HashSet<(usize, usize)>;

#[aoc_generator(day3)]
fn parse(input: &str) -> Input {
    input
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.chars().enumerate().filter_map(
                move |(column, c)| {
                    if c == '#' { Some((column, row)) } else { None }
                },
            )
        })
        .collect::<HashSet<(usize, usize)>>()
}

fn distances(a: Point, b: Point) -> Point {
    (a.0.abs_diff(b.0), a.1.abs_diff(b.1))
}

#[aoc(day3, part1)]
fn part1(input: &Input) -> usize {
    let mut squares = HashSet::new();

    for corner1 in input {
        for corner2 in input.iter().filter(|crn| *crn != corner1) {
            let deltas = distances(*corner1, *corner2);
            if deltas.0 != deltas.1 {
                continue;
            }
            let opt_corner3 = (corner2.0, corner1.1);
            let opt_corner4 = (corner1.0, corner2.1);
            if [corner1, corner2].contains(&&opt_corner3)
                || [corner1, corner2].contains(&&opt_corner4)
            {
                continue;
            }
            if input.contains(&opt_corner3) && input.contains(&opt_corner4) {
                squares.insert(
                    vec![*corner1, *corner2, opt_corner3, opt_corner4]
                        .into_iter()
                        .sorted()
                        .collect::<Vec<_>>(),
                );
            }
        }
    }

    squares.len()
}

// A tilted square can be determiend by computing the squared distance between all four points. Then
// treating four as sides that must be equal and two as diagonals that must be equal.
// All distances must be non-zero
fn is_tilted_square(points: &[Point]) -> bool {
    let mut squared_distances = Vec::new();

    for (idx, p1) in points.iter().enumerate() {
        for p2 in &points[idx + 1..] {
            let delta = distances(*p1, *p2);
            squared_distances.push(delta.0 * delta.0 + delta.1 * delta.1);
        }
    }
    squared_distances.sort();
    let side = squared_distances[0];

    assert_eq!(squared_distances.len(), 6);

    side > 0
        && squared_distances[1] == side
        && squared_distances[2] == side
        && squared_distances[3] == side
        // Diagonals
        && squared_distances[4] == 2 * side
        && squared_distances[5] == 2 * side
}

#[aoc(day3, part2)]
fn part2(input: &Input) -> usize {
    let mut squares = HashSet::new();

    for &corner1 in input {
        for &corner2 in input.iter().filter(|crn| **crn != corner1) {
            let delta = distances(corner1, corner2);

            let options = [
                (
                    (
                        corner1.0 as isize - delta.1 as isize,
                        corner1.1 as isize + delta.0 as isize,
                    ),
                    (
                        corner2.0 as isize - delta.1 as isize,
                        corner2.1 as isize + delta.0 as isize,
                    ),
                ),
                (
                    (
                        corner1.0 as isize + delta.1 as isize,
                        corner1.1 as isize - delta.0 as isize,
                    ),
                    (
                        corner2.0 as isize + delta.1 as isize,
                        corner2.1 as isize - delta.0 as isize,
                    ),
                ),
            ];

            for (opt_corner3, opt_corner4) in
                options.iter().filter(|((oc3x, oc3y), (oc4x, oc4y))| {
                    [oc3x, oc3y, oc4x, oc4y].iter().all(|n| **n >= 0_isize)
                })
            {
                let opt_corner3 = (opt_corner3.0 as usize, opt_corner3.1 as usize);
                let opt_corner4 = (opt_corner4.0 as usize, opt_corner4.1 as usize);
                if input.contains(&opt_corner3) && input.contains(&opt_corner4) {
                    let mut opt_square = [corner1, corner2, opt_corner3, opt_corner4];
                    opt_square.sort();
                    if is_tilted_square(&opt_square) {
                        squares.insert(opt_square);
                    }
                }
            }
        }
    }

    squares.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(&parse(
                "#...#
.....
.....
.....
#...#"
            )),
            1
        );
    }

    #[test]
    fn part1_example2() {
        assert_eq!(
            part1(&parse(
                ".#..#
.....
.....
.#..#
.....
"
            )),
            1
        );
    }

    #[test]
    fn part1_example3() {
        assert_eq!(
            part1(&parse(
                ".....
.....
.##..
.##..
.....
"
            )),
            1
        );
    }

    #[test]
    fn part1_example4() {
        assert_eq!(
            part1(&parse(
                "#.###
.##.#
##.##
.#.#.
.##.#
"
            )),
            1
        );
    }

    #[test]
    fn part1_example9() {
        assert_eq!(
            part1(&parse(
                "#.#.#
.....
#.#.#
.....
#.#.#"
            )),
            5
        );
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            part2(&parse(
                "#...#
.....
.....
.....
#...#"
            )),
            1
        );
    }

    #[test]
    fn part2_example2() {
        assert_eq!(
            part2(&parse(
                ".#...
....#
.....
#....
...#.
"
            )),
            1
        );
    }

    #[test]
    fn part2_example3() {
        assert_eq!(
            part2(&parse(
                "..#..
.....
#...#
.....
..#..
"
            )),
            1
        );
    }

    #[test]
    fn part2_example4() {
        assert_eq!(
            part2(&parse(
                "....#..
.......
#......
.......
......#
.......
..#....
"
            )),
            1
        );
    }

    #[test]
    fn part2_example5() {
        assert_eq!(
            part2(&parse(
                "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"
            )),
            6
        );
    }

    #[test]
    fn part2_example6() {
        assert_eq!(
            part2(&parse(
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"
            )),
            6
        );
    }

    #[test]
    fn part2_example7() {
        assert_eq!(
            part2(&parse(
                "#.###
.##.#
##.##
.#.#.
.##.#
"
            )),
            5
        );
    }

    #[test]
    fn part2_example8() {
        assert_eq!(
            part2(&parse(
                "#######
#######
#######
#######
#######
#######
#######
"
            )),
            196
        );
    }

    #[test]
    fn part2_is_square() {
        assert!(is_tilted_square(&[(1, 1), (1, 4), (4, 1), (4, 4)]));
    }
    #[test]
    fn part2_is_squarer2() {
        assert!(is_tilted_square(&[(2, 0), (4, 2), (2, 4), (0, 2)]));
    }
    #[test]
    fn part2_is_squarer3() {
        assert!(!is_tilted_square(&[(2, 0), (3, 2), (2, 4), (1, 2)]));
    }
}
