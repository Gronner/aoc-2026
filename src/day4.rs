use std::collections::HashSet;

use aoc_runner_derive::{aoc, aoc_generator};
#[aoc_generator(day4)]
fn parse(input: &str) -> Vec<String> {
    input
        .lines()
        .map(|l| l.to_string())
        .collect()
}

fn smalles_period(barcode: &str) -> usize {
    for i in 1..(barcode.len() + 1) {
        let mut found = true;

        for j in 0..i {
            let mut set: HashSet<char> = HashSet::from_iter(barcode[j..].chars().step_by(i));
            set.remove(&'?');
            if set.len() > 1 {
                found = false;
                break
            }
        }
        if found {
            return i;
        }
    }
    0
}


#[aoc(day4, part1)]
fn part1(input: &[String]) -> usize {
    input.iter().map(|barcode| smalles_period(barcode)).sum()
}

#[aoc(day4, part2)]
fn part2(input: &[String]) -> usize {
    smalles_period(&input.join(""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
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
        assert_eq!(
            part2(&parse(
                "rro??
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
"
            )),
            16
        );
    }
}
