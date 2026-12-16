use aoc26::Solution;

pub struct Eighth;

impl Solution for Eighth {
    fn title() -> &'static str {
        "Day Eight: Word Pass"
    }

    fn input() -> &'static str {
        include_str!("../../input/actual/08")
    }

    fn example_input() -> &'static str {
        include_str!("../../input/example/08")
    }

    fn part_one(input: &str) -> String {
        part_one(input)
    }

    fn part_two(input: &str) -> String {
        part_two(input)
    }
}

fn parse_input<'a>(input: &'a str) -> (&'a str, usize, usize) {
    let mut lines = input.trim().lines();

    let seed = lines.next().unwrap().split(": ").nth(1).unwrap();
    let start = lines.next().unwrap().split(": ").nth(1).unwrap().parse::<usize>().unwrap();
    let length = lines.next().unwrap().split(": ").nth(1).unwrap().parse::<usize>().unwrap();

    ( seed, start, length )
}

fn part_one(input: &str) -> String {
    let (seed, start, length) = parse_input(input);

    let mut string = seed.to_string();
    let mut copy_start = 0;
    let mut copy_length = 1;

    while string.len() < start + length {
        for char in string.chars().skip(copy_start).take(copy_length).collect::<Vec<_>>().into_iter().rev() {
            string.push(char);
        }

        copy_start += 1;
        copy_length += 1;
    }

    string.chars().skip(start - 1).take(length).collect()
}

fn part_two(input: &str) -> String {
    let (seed, start, length) = parse_input(input);

    let mut chars = Vec::<char>::new();
    let seed_length = seed.len();

    for i in 0..length {
        let mut i = (100_000_000_000_000 + start + i) - 1;

        while i >= seed_length {
            let n = (1 + (8 * (i - seed_length) + 1).isqrt()) / 2;
            let k = i - seed_length - n * (n - 1) / 2;
            i = 2 * n - 2 - k;
        }

        chars.extend(seed.chars().nth(i as usize));
    }

    chars.iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let expected = "pdtcsgcmgdtcmwpd";
        let actual = part_one(Eighth::input());
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_two() {
        let expected = "wpdtmcsgwpddgmwp";
        let actual = part_two(Eighth::input());
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_one_examples() {
        assert_eq!("dceacbed", part_one(Eighth::example_input()))
    }

    #[test]
    fn test_part_two_examples() {
        assert_eq!("edebcaac", part_two(Eighth::example_input()))
    }
}
