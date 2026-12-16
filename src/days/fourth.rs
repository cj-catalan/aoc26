use aoc26::{Color, Solution};

pub struct Fourth;

impl Solution for Fourth {
    fn title() -> &'static str {
        "Day Four: Perilous Pier"
    }

    fn input() -> &'static str {
        include_str!("../../input/actual/04")
    }

    fn example_input() -> &'static str {
        include_str!("../../input/example/04")
    }

    fn part_one(input: &str) -> String {
        part_one(input).to_string()
    }

    fn part_two(input: &str) -> String {
        part_two(input).to_string()
    }
}

fn parse_input(input: &str) -> Vec<Vec<Color>> {
    input.trim()
        .lines()
        .map(|l| l.chars().map(<Color as From<char>>::from).collect::<Vec<Color>>())
        .collect::<Vec<_>>()
}

fn min_instructions(colors: &[Color]) -> usize {
    'o: for instruction_length in 1usize..colors.len() {
        for j in 0..instruction_length {
            let mut uniq = Color::Illegible;

            for color in colors[j..].iter().copied().step_by(instruction_length) {
                if uniq == Color::Illegible {
                    uniq = color;
                }
                
                if ![Color::Illegible, uniq].contains(&color) {
                    continue 'o;
                }
            }
        }

        return instruction_length;
    }

    colors.len()
}

fn part_one(input: &str) -> usize {
    let mut total = 0;

    let lines = parse_input(input);
    
    for colors in lines {
        total += min_instructions(&colors);
    }

    total
}

fn part_two(input: &str) -> usize { 
    let colors = parse_input(input).into_iter().flatten().collect::<Vec<_>>();

    min_instructions(&colors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let expected = 8066;
        let actual = part_one(Fourth::input());
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_two() {
        let expected = 1959;
        let actual = part_two(Fourth::input());
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_one_examples() {
        assert_eq!(16, part_one(Fourth::example_input()));
    }

    #[test]
    fn test_part_two_examples() {
        assert_eq!(29, part_two(Fourth::example_input()));
        assert_eq!(16, part_two("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"));
    }
}
