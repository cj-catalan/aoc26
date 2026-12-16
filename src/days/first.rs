use std::collections::HashMap;

use aoc26::Solution;

pub struct First;

impl Solution for First {
    fn title() -> &'static str {
        "Day One: Dusty Shed"
    }

    fn input() -> &'static str {
        include_str!("../../input/actual/01")
    }

    fn example_input() -> &'static str {
        include_str!("../../input/example/01")
    }

    fn part_one(input: &str) -> String {
        part_one(input).to_string()
    }

    fn part_two(input: &str) -> String {
        part_two(input).to_string()
    }
}

fn parse_input(input: &str) -> Vec<usize> {
    input.trim().lines().map(|l| l.parse::<usize>().unwrap()).collect()
}

fn part_one(input: &str) -> usize {
    let nums = parse_input(input);
    let mut counts = [0usize; 1000];
    let mut top = [(0usize, 0usize); 3];

    for num in nums {
        counts[num] += 1;

        let count = counts[num];

        if let Some(i) = top.iter().enumerate().find_map(|(i, &(n, _))| (n == num).then_some(i)) {
            top[i].1 += 1;

            if i > 0 && top[i].1 > top[i - 1].1 {
                top.swap(i, i - 1);
            }
        } else if let Some(i) = top.iter().enumerate().find_map(|(i, &(_, c))| (count > c).then_some(i)) {
            for j in (i+1..top.len()).rev() {
                top[j] = top[j - 1];
            }

            top[i] = (num, count);
        }
    }

    top.iter().fold(1, |a, &(x, _)| a * x)
}

fn part_two(input: &str) -> usize {
    let nums = parse_input(input);

    let mut counts = HashMap::<usize, usize>::new();

    for num in nums {
        *counts.entry(num).or_default() += 1;
    }

    let mut num_counts = counts.into_iter().collect::<Vec<_>>();

    num_counts.sort_by_key(|&(_, count)| count);

    num_counts[0..3].iter().fold(1, |a, &(x, _)| a * x)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let expected = 30_132_480;
        let actual = part_one(First::input());
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_two() {
        let expected = 13_971_330;
        let actual = part_two(First::input());
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_one_examples() {
        assert_eq!(186_276, part_one(First::example_input()));
    }

    #[test]
    fn test_part_two_examples() {
        assert_eq!(193_050, part_two(First::example_input()));
    }
}
