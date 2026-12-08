use aoc_runner_derive::{aoc, aoc_generator};
#[aoc_generator(day8)]
fn parse(input: &str) -> (String, usize, usize) {
    let mut values = input
        .lines()
        .map(|line| line.rsplit_once(' ').unwrap().1.to_string());
    (
        values.next().unwrap(),
        values.next().unwrap().parse().unwrap(),
        values.next().unwrap().parse().unwrap(),
    )
}

fn generate_password(seed: &str, start: usize, length: usize) -> String {
    let mut password = String::with_capacity(length);
    for i in start - 1..start + length - 1 {
        let mut pos_in_seed = i;
        // Iteratively backcompute the char in the original seed that would be at position i
        while pos_in_seed >= seed.len() {
            // min_len - seed_len
            let offset = pos_in_seed - seed.len();
            // Solve for step: offset = (step * (step + 1)) / 2
            // This estimates which step is writing a letter
            #[allow(clippy::manual_div_ceil)]
            let step = (1 + usize::isqrt(1 + 8 * offset)) / 2;
            let pos_in_step = offset - step * (step - 1) / 2;
            // Looking at the example it can be determined that
            // The pos in steps letter is 2 * step - 2 - pos_in_step
            pos_in_seed = 2 * step - 2 - pos_in_step;
        }
        password.push(seed.as_bytes()[pos_in_seed] as char);
    }
    password
}

#[aoc(day8, part1)]
fn part1(input: &(String, usize, usize)) -> String {
    generate_password(&input.0, input.1, input.2)
}

#[aoc(day8, part2)]
fn part2(input: &(String, usize, usize)) -> String {
    generate_password(&input.0, input.1 + 100_000_000_000_000, input.2)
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
