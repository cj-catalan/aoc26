use std::collections::{HashMap, HashSet};

use aoc26::{Coord, Solution};

pub struct Sixth;

impl Solution for Sixth {
    fn title() -> &'static str {
        "Day Six: Obscured Airfield"
    }

    fn input() -> &'static str {
        include_str!("../../input/actual/06")
    }

    fn example_input() -> &'static str {
        include_str!("../../input/example/06")
    }

    fn part_one(input: &str) -> String {
        part_one(input).to_string()
    }

    fn part_two(input: &str) -> String {
        if input == Sixth::example_input() {
            part_two(input, GIVENS_EXAMPLE, 7).to_string()
        } else {
            part_two(input, GIVENS, 2026).to_string()
        }
    }
}

pub static GIVENS: [Coord; 3] = [Coord { x: 47, y: 30 }, Coord { x: 29, y: 59 }, Coord { x: 56, y: 35 }];
pub static GIVENS_EXAMPLE: [Coord; 3] = [Coord { x: 11, y: 20 }, Coord { x: 10, y: 22 }, Coord { x: 12, y: 20 }];

fn parse_input(input: &str) -> HashMap<usize, Vec<usize>> {
    let mut neighbours = HashMap::<usize, Vec<usize>>::new();

    for line in input.trim().lines() {
        let (lhs, rhs) = line.split_once("-").unwrap();
        let lhs = lhs.parse::<usize>().unwrap();
        for rhs in rhs.split(",") {
            let rhs = rhs.parse::<usize>().unwrap();
            neighbours.entry(lhs).or_default().push(rhs);
            neighbours.entry(rhs).or_default().push(lhs);
        }
    }

    neighbours
}

fn part_one(input: &str) -> usize {
    let neighbours = parse_input(input);

    let outer_nodes = neighbours.iter()
        .filter(|(_, nodes)| nodes.len() <= 3)
        .map(|(&nodes, _)| nodes)
        .collect::<Vec<_>>();

    let mut visited = HashSet::<usize>::from_iter(outer_nodes.iter().copied());

    let mut curr_layer = outer_nodes;
    let mut next_layer = Vec::new();

    loop {
        next_layer.clear();

        for node in &curr_layer {
            for neighbour in neighbours[node].iter().copied() {
                if visited.insert(neighbour) {
                    next_layer.push(neighbour);
                }
            }
        }

        assert!(!next_layer.is_empty(), "No solution");

        if next_layer.len() == 1 {
            return next_layer[0];
        }

        (curr_layer, next_layer) = (next_layer, curr_layer);
    }
}

fn part_two(input: &str, givens: [Coord; 3], id: usize) -> Coord {
    let neighbours = parse_input(input);

    let mut visited = HashSet::new();

    let top_left = neighbours.iter().find(|(_, nodes)| nodes.len() == 2).map(|(&node, _)| node).unwrap();
    visited.insert(top_left);

    let mut grid = vec![top_left];
    let mut curr = top_left;

    // build the first row
    while let Some(node) = neighbours[&curr].iter().find(|idx| neighbours[idx].len() == 3 && visited.insert(**idx)).copied() {
        grid.push(node);
        curr = node;
    }

    let top_right = neighbours[&curr].iter().find(|idx| neighbours[idx].len() == 2 && visited.insert(**idx)).copied().unwrap();
    
    grid.push(top_right);

    let width = grid.len();
    let mut y = 0;

    // build the rest of the grid
    while y < width - 1 {
        let mut next_row = Vec::new();

        for node in grid.iter().skip(width * y).take(width) {
            let neighbour = neighbours[node].iter().find(|idx| visited.insert(**idx)).copied().unwrap();
            next_row.push(neighbour);
        }

        grid.extend(next_row);

        y += 1;
    }

    let coords = grid.iter().enumerate().fold((None, None, None, None), |(target, one, two, three), (i, &node)| {
        let coord = Coord::new((i % width) as i64, (i / width) as i64);

        match node {
            n if n == id => (Some(coord), one, two, three),
            1 => (target, Some(coord), two, three),
            2 => (target, one, Some(coord), three),
            3 => (target, one, two, Some(coord)),
            _ => (target, one, two, three)
        }
    });

    let mut target = coords.0.expect("Couldn't find target");
    let mut one = coords.1.expect("Couldn't find 1");
    let mut two = coords.2.expect("Couldn't find 2");
    let mut three = coords.3.expect("Couldn't find 3");

    let max_x = (width - 1) as i64;
    let dimensions = Coord::new(max_x, max_x);
    let center = Coord::new(max_x / 2, max_x / 2);

    let one_given = givens[0];
    let two_given = givens[1];
    let three_given = givens[2];

    let mut i = 1;

    while one_given.x - two_given.x != one.x - two.x 
    || one_given.x - three_given.x != one.x - three.x 
    || two_given.x - three_given.x != two.x - three.x
    || one_given.y - two_given.y != one.y - two.y 
    || one_given.y - three_given.y != one.y - three.y 
    || two_given.y - three_given.y != two.y - three.y {
        one.rol(center);
        two.rol(center);
        three.rol(center);
        target.rol(center);

        if i % 4 == 0 && i != 0 {
            one.flx(dimensions);
            two.flx(dimensions);
            three.flx(dimensions);
            target.flx(dimensions);
        }

        i += 1;
    }

    let top_left = Coord { x: one_given.x - one.x, y: one_given.y - one.y };

    Coord { x: top_left.x + target.x, y: top_left.y + target.y }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let expected = 1330;
        let actual = part_one(Sixth::input());
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_two() {
        let expected = Coord { x: 35, y: 54 };
        let actual = part_two(Sixth::input(), GIVENS, 2026);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_one_examples() {
        assert_eq!(6, part_one(Sixth::example_input()));
    }

    #[test]
    fn test_part_two_examples() {
        assert_eq!(Coord { x: 12, y: 22 }, part_two(Sixth::example_input(), GIVENS_EXAMPLE, 7));
    }
}
