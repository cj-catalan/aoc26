use std::collections::HashSet;

use aoc26::Solution;

pub struct Fifth;

impl Solution for Fifth {
    fn title() -> &'static str {
        "Day Five: Rhythmic Factory"
    }

    fn input() -> &'static str {
        include_str!("../../input/actual/05")
    }

    fn example_input() -> &'static str {
        include_str!("../../input/example/05")
    }

    fn part_one(input: &str) -> String {
        part_one(input).to_string()
    }

    fn part_two(input: &str) -> String {
        part_two(input).to_string()
    }
}

#[derive(Clone, Copy, Debug)]
enum Button {
    Num(usize),
    Mul(usize),
    Div(usize),
    Map(usize, usize),
    Oct,
    Bksp
}

impl Button {
    fn operate(self, num: usize) -> usize {
        match self {
            Button::Mul(x) => num * x,
            Button::Div(x) => num / x,
            Button::Bksp => num / 10,
            Button::Num(x) => num * 10 + x,
            Button::Oct => to_octal(num),
            Button::Map(x, y) => map_digits(num, x, y)
        }
    }

    fn does_something(self, num: usize) -> bool {
        match self {
            Button::Num(_) => true,
            Button::Oct => num > 0,
            Button::Bksp => num > 0,
            Button::Mul(x) => x > 1 && num > 0,
            Button::Div(x) => x > 1 && num > 0,
            Button::Map(x, _) => contains_digit(num, x)
        }
    }
}

fn to_octal(mut num: usize) -> usize {
    let mut octal = 0;
    let mut i = 1;

    while num > 0 {
        let remainder = num % 8;

        octal += remainder * i;
        
        num /= 8;
        i *= 10;
    }

    octal
}

fn map_digits(mut num: usize, from: usize, to: usize) -> usize {
    if num == 0 && from == 0 {
        return to;
    }

    let mut new = 0;
    let mut i = 1;

    while num > 0 {
        let digit = num % 10;

        if digit == from {
            new += to * i;
        } else {
            new += digit * i;
        }

        num /= 10;
        i *= 10;
    }

    new
}

fn contains_digit(mut num: usize, digit: usize) -> bool {
    if num == digit {
        return true;
    }
    
    while num > 0 {
        if num % 10 == digit {
            return true;
        }

        num /= 10;
    }

    false
}

fn parse_input(input: &str) -> Vec<Button> {
    input.trim().split_whitespace().map(|s| {
        let chars = s.chars().skip(1).take(4).collect::<Vec<_>>();
        
        match chars.as_slice() {
            ['*', n, ..] => Button::Mul(n.to_digit(10).unwrap() as usize),
            ['/', n, ..] => Button::Div(n.to_digit(10).unwrap() as usize),
            [n, '-', '>', m] => Button::Map(n.to_digit(10).unwrap() as usize, m.to_digit(10).unwrap() as usize),
            ['o', 'c', 't', ..] => Button::Oct,
            ['b', 'k', 's', 'p'] => Button::Bksp,
            [n, ..] => Button::Num(n.to_digit(10).unwrap() as usize),
            _ => panic!()
        }
    }).collect()
}

fn part_one(input: &str) -> usize {
    let buttons = parse_input(input);

    let mut seen = HashSet::<usize>::new();

    rec(&buttons, &mut seen, 0, 3)
}

fn rec(buttons: &[Button], seen: &mut HashSet<usize>, curr: usize, depth: usize) -> usize {
    if depth == 0 {
        return 0;
    }
    
    let mut sum = 0;

    for but in buttons.iter().filter(|button| button.does_something(curr)).copied() {
        let new = but.operate(curr);

        if seen.insert(new) {
            sum += new;
        }

        sum += rec(buttons, seen, new, depth - 1);
    }

    sum
}

fn part_two(input: &str) -> usize {
    let buttons = parse_input(input);

    let mut sum = 0;
    let mut seen = HashSet::<usize>::new();
    let mut stack = vec![0usize];
    
    while let Some(num) = stack.pop() {
        for but in buttons.iter().filter(|button| button.does_something(num)).copied() {
            let new = but.operate(num);

            if new > 9999 {
                continue;
            }

            if seen.insert(new){
                stack.push(new);
                sum += new;
            }
        }
    }

    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let expected = 22_743;
        let actual = part_one(Fifth::input());
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_two() {
        let expected = 42_939_414;
        let actual = part_two(Fifth::input());
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_one_examples() {
        assert_eq!(4268, part_one(Fifth::example_input()));
    }

    #[test]
    fn test_part_two_examples() {
        assert_eq!(35_332_647, part_two(Fifth::example_input()));
    }
}
