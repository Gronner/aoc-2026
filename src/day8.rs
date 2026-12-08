use aoc_runner_derive::{aoc, aoc_generator};
#[aoc_generator(day8)]
fn parse(input: &str) -> (String, usize, usize) {
    let values = input
        .lines()
        .map(|line| line.rsplit_once(' ').unwrap().1.to_string())
        .collect::<Vec<_>>();
    (
        values[0].clone(),
        values[1].parse().unwrap(),
        values[2].parse().unwrap(),
    )
}

#[aoc(day8, part1)]
fn part1(input: &(String, usize, usize)) -> String {
    let (mut stream, start, length) = input.clone();
    let min_len = start + length;

    let mut step = 1;
    while stream.len() < min_len {
        let mut tmp = stream.clone();
        tmp.extend((stream[step - 1..step + step - 1]).chars().rev());
        stream = tmp;
        step += 1;
    }

    (stream[start - 1..start + length - 1]).to_string()
}

// 0..1 = 1
// 1..3 = 2
// 3..6 = 3
// 6..10 = 4

#[aoc(day8, part2)]
fn part2(input: &(String, usize, usize)) -> String {
    let (seed, start, length) = input.clone();
    let start = start + 100000000000000;
    let seed = seed.chars().collect::<Vec<_>>();
    let mut password = String::new();
    for i in start - 1..start + length - 1 {
        let mut pos_in_seed = i;
        // Recursivle backcompute the char in the original seed that would be at position i
        while pos_in_seed >= seed.len() {
            // I is not small enough yet
            // min_len - seed_len
            let m = pos_in_seed - seed.len();
            // Solve for step: m = (step * (step + 1)) / 2
            // This estimates which step is writing a letter
            let step = (1 + usize::isqrt(1 + 8 * m)) / 2;
            // pos_in_step = (pos_in_seed - seed_len) - (step * (step - 1)) / 2
            let pos_in_step = m - step * (step - 1) / 2;
            // Looking at the example it can be determined that
            // The pos in steps letter is 2 * step - 2 - pos_in_step
            pos_in_seed = 2 * step - 2 - pos_in_step;
        }
        password.push(seed[pos_in_seed]);
    }
    password
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(&parse(
                "Seed: abcde
Password start: 60
Password length: 8"
            )),
            "dceacbed"
        );
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            part2(&parse(
                "Seed: abcde
Password start: 60
Password length: 8"
            )),
            "edebcaac"
        );
    }
}
