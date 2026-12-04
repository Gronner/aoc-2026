use aoc_runner_derive::{aoc, aoc_generator};
#[aoc_generator(day4)]
fn parse(input: &str) -> Vec<Vec<Color>> {
    input
        .lines()
        .map(|line| line.chars().map(|c| Color::try_from(c).unwrap()).collect())
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Any,
}

impl TryFrom<char> for Color {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            '?' => Ok(Self::Any),
            c => Err(format!("Unknown color: {c}")),
        }
    }
}

impl Color {
    fn is_any(self) -> bool {
        self == Self::Any
    }
}

// Build a pattern that either covers the barcode or fails
// - Letters are equal in the same position
// - A position only contains '?'
// - A position only contains a mixture of the same letter and '?'
fn fits_period(barcode: &[Color], n: usize) -> bool {
    let mut pattern = vec![Color::Any; n];
    for (i, &c) in barcode.iter().enumerate() {
        if c.is_any() {
            continue;
        }
        let slot = &mut pattern[i % n];
        if slot.is_any() {
            *slot = c;
        } else if *slot != c {
            return false;
        }
    }
    true
}

fn smallest_period(barcode: &[Color]) -> usize {
    (1..=barcode.len())
        .find(|&n| fits_period(barcode, n))
        .expect("Encountered empty input.")
}

#[aoc(day4, part1)]
fn part1(input: &[Vec<Color>]) -> usize {
    input.iter().map(|b| smallest_period(b)).sum()
}

#[aoc(day4, part2)]
fn part2(input: &[Vec<Color>]) -> usize {
    let barcode = input.iter().flatten().copied().collect::<Vec<_>>();
    smallest_period(&barcode)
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
