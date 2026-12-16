use aoc26::Solution;

pub struct Third;

impl Solution for Third {
    fn title() -> &'static str {
        "Day Three: Foggy Forest"
    }

    fn input() -> &'static str {
        include_str!("../../input/actual/03")
    }

    fn example_input() -> &'static str {
        include_str!("../../input/example/03")
    }

    fn part_one(input: &str) -> String {
        part_one(input).to_string()
    }

    fn part_two(input: &str) -> String {
        part_two(input).to_string()
    }
}

fn parse_input(input: &str) -> (Vec<usize>, usize) {
    let width = input.lines().nth(0).unwrap().len();
    
    let indices = input.trim()
        .chars()
        .filter(|c| ['#', '.'].contains(c))
        .enumerate()
        .filter(|(_, c)| *c == '#')
        .map(|(i, _)| i)
        .collect();

    (indices, width)
}

fn part_one(input: &str) -> usize {
    let mut squares = 0;

    let (indices, width) = parse_input(input);

    for (i, top_left) in indices.iter().copied().enumerate() {
        for top_right in indices[i + 1..].iter().copied() {
            if top_right / width != top_left / width {
                break;
            }

            let bottom_left = top_left + width * (top_right - top_left);
            let bottom_right = bottom_left + (top_right - top_left);

            if indices[i..].binary_search(&bottom_left).is_ok() 
            && indices[i..].binary_search(&bottom_right).is_ok() 
            {
                squares += 1;
            }
        }
    }

    squares
}

fn part_two(input: &str) -> usize {
    let mut squares = 0;

    let (indices, width) = parse_input(input);

    for (i, top_left) in indices.iter().copied().enumerate() {
        for top_right in indices[i + 1..].iter().copied() {
            let (tl_x, tl_y) = (top_left % width, top_left / width);
            let (tr_x, tr_y) = (top_right % width, top_right / width);
            
            if tr_x > tl_x {
                let dx = tr_x - tl_x;
                let dy = tr_y - tl_y;

                let bottom_left = top_left + dx * width - dy;
                let bottom_right = bottom_left + dx + dy * width;

                if bottom_left % width > tl_x {
                    // out of bounds
                    continue;
                }
                
                if indices[i..].binary_search(&bottom_left).is_ok() 
                && indices[i..].binary_search(&bottom_right).is_ok() 
                {
                    squares += 1;
                }
            }
        }
    }

    squares
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let expected = 377;
        let actual = part_one(Third::input());
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_two() {
        let expected = 1773;
        let actual = part_two(Third::input());
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_one_examples() {
        assert_eq!( 1, part_one(Third::example_input()));
        assert_eq!( 1, part_one("##...\n##...\n.....\n.....\n....."));
        assert_eq!( 1, part_one("#...#\n.....\n.....\n.....\n#...#"));
        assert_eq!( 1, part_one(".#..#\n.....\n.....\n.#..#\n....."));
        assert_eq!( 1, part_one(".....\n.....\n.##..\n.##..\n....."));
        assert_eq!( 2, part_one("#..#\n.##.\n.##.\n#..#"));
        assert_eq!( 2, part_one("#...#\n.....\n..#.#\n.....\n#.#.#"));
        assert_eq!( 2, part_one("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#"));
        assert_eq!( 2, part_one(".##..\n.##.#\n.....\n#.##.\n..##."));
        assert_eq!( 5, part_one("#.#.#\n.....\n#.#.#\n.....\n#.#.#"));
        assert_eq!(30, part_one("#####\n#####\n#####\n#####\n#####"));
    }

    #[test]
    fn test_part_two_examples() {
        assert_eq!(  5, part_two(Third::example_input()));
        assert_eq!(  1, part_two(".#...\n....#\n.....\n#....\n...#."));
        assert_eq!(  1, part_two("..#..\n.....\n#...#\n.....\n..#.."));
        assert_eq!(  1, part_two("....#..\n.......\n#......\n.......\n......#\n.......\n..#...."));
        assert_eq!(  6, part_two("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#"));
        assert_eq!(  6, part_two("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#.."));
        assert_eq!(196, part_two("#######\n#######\n#######\n#######\n#######\n#######\n#######"));
    }
}
