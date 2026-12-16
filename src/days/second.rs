use std::cmp::Ordering;

use aoc26::{Color, Solution};

pub struct Second;

impl Solution for Second {
    fn title() -> &'static str {
        "Day Two: Fulminating Farmland"
    }

    fn input() -> &'static str {
        include_str!("../../input/actual/02")
    }

    fn example_input() -> &'static str {
        include_str!("../../input/example/02")
    }

    fn part_one(input: &str) -> String {
        part_one(input).to_string()
    }

    fn part_two(input: &str) -> String {
        part_two(input).to_string()
    }
}

fn parse_input(input: &str) -> Vec<Color> {
    input.trim().chars().map(Color::from).collect()
}

fn count_steps(colors: &[Color]) -> usize {
    let mut steps = 0;
    let mut curr = Color::R;

    for &next in colors {
        let delta = (curr as i8).abs_diff(next as i8) as usize;

        if next <= curr {
            steps += 6 - delta;
        } else {
            steps += delta;
        }

        curr = next;
    }

    steps
}

pub fn part_one(input: &str) -> usize {
    let colors = parse_input(input);

    count_steps(&colors)
}

pub fn part_two(input: &str) -> usize {
    let mut colors = parse_input(input);

    colors.sort_by(|a, b| {
        match (a, b) {
            (Color::R, _) => Ordering::Less,
            (_, Color::R) => Ordering::Greater,
            _ => b.cmp(&a)
        }
    });

    count_steps(&colors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let expected = 3268;
        let actual = part_one(Second::input());
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_two() {
        let expected = 5575;
        let actual = part_two(Second::input());
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_one_examples() {
        assert_eq!(16, part_one(Second::example_input()));
        assert_eq!(11, part_one("roygbv"));
        assert_eq!(30, part_one("vbgyor"));
        assert_eq!(35, part_one("vvvvvv"));
    }

    #[test]
    fn test_part_two_examples() {
        assert_eq!( 25, part_two(Second::example_input()));
        assert_eq!( 32, part_two("rybryb"));
        assert_eq!( 33, part_two("vrvbvg"));
        assert_eq!( 55, part_two("groovyyoyo"));
        assert_eq!(103, part_two("roygbvroygbvroygbv"));
    }
}
