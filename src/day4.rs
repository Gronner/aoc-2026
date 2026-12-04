use std::iter;

use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
#[aoc_generator(day4)]
fn parse(input: &str) -> Vec<String> {
    input.lines().map(|line| line.to_owned()).collect()
}

#[aoc(day4, part1)]
fn part1(input: &[String]) -> usize {
    let mut max_inst_total: usize = 0;
    for barcode in input {
        let length = barcode.len();
        let mut max_inst = 1;
        if barcode.chars().all_equal() || barcode.chars().filter(|c| *c != '?').all_equal() {
            max_inst_total += 1;
        } else if barcode.contains('?') {
            // o??v???y
            // Create chunks and compare if these chunks merge cleanly:
            // - Letters are equal in the same position
            // - A position only contains '?'
            // - A position only contains a mixture of the same letter and '?'
            while max_inst <= length {
                let parts = barcode.chars().collect::<Vec<char>>();
                let parts = parts.chunks(max_inst).collect::<Vec<_>>();
                let mut found = true;
                for i in 0..max_inst {
                    let column = parts
                        .iter()
                        .map(|part| {
                            let value = part.get(i);
                            if matches!(value, Some('?')) {
                                None
                            } else {
                                value
                            }
                        })
                        .collect::<Vec<Option<&char>>>();
                    // All None (this includes '?') or the same letter
                    if column.iter().all_equal() {
                        continue;
                    }
                    // Check mergability
                    let first_character = column
                        .iter()
                        .find(|chr| chr.is_some())
                        .unwrap()
                        .unwrap();
                    for chr in column {
                        if let Some(c) = chr
                            && c != first_character
                        {
                            found = false;
                            break;
                        }
                    }
                }
                if found {
                    max_inst_total += max_inst;
                    break;
                }
                max_inst += 1;
            }
        } else {
            let length = barcode.len();
            let mut max_inst = 1;
            let mut longest_suffix = String::with_capacity(length);
            while max_inst <= length {
                longest_suffix.push(barcode.chars().nth(max_inst - 1).unwrap());
                if iter::repeat_n(&longest_suffix, length / max_inst + 1)
                    .join("")
                    .starts_with(barcode)
                {
                    max_inst_total += max_inst;
                    break;
                }
                max_inst += 1;
            }
        }
    }
    max_inst_total
}

#[aoc(day4, part2)]
fn part2(input: &[String]) -> usize {
    part1(&[input.join("")])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part1_example() {
        assert_eq!(
            part1(&parse(
                "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"
            )),
            16
        );
    }

    #[test]
    fn part1_example1() {
        assert_eq!(part1(&parse("rgbrgbrgbr")), 3);
    }

    #[test]
    fn part1_example2() {
        assert_eq!(part1(&parse("?rv")), 2);
    }

    #[test]
    fn part1_example3() {
        assert_eq!(part1(&parse("o??v???y")), 5);
    }

    #[test]
    fn part1_example4() {
        assert_eq!(part1(&parse("??bg?v??")), 4);
    }

    #[test]
    fn part1_example5() {
        assert_eq!(part1(&parse("??b?????")), 1);
    }

    #[test]
    fn part1_example6() {
        assert_eq!(part1(&parse("???")), 1);
    }

    // Regression: Detect off by one
    #[test]
    fn part1_example7() {
        assert_eq!(part1(&parse("rgbv")), 4);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse("rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
")), 16);
    }
}
