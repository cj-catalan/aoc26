use std::{collections::HashMap, str::FromStr};

use aoc26::{Coord, Solution};

pub struct Seventh;

impl Solution for Seventh {
    fn title() -> &'static str {
        "Day Seven: Lava Flows"
    }

    fn input() -> &'static str {
        include_str!("../../input/actual/07")
    }

    fn example_input() -> &'static str {
        include_str!("../../input/example/07")
    }

    fn part_one(input: &str) -> String {
        part_one(input).to_string()
    }

    fn part_two(input: &str) -> String {
        match part_two(input) {
            Some(coord) => coord.to_string(),
            None => "No Solution".to_string()
        }
    }
}

#[derive(Debug)]
enum Ins<'a> {
    Exact(Coord),
    Between(&'a str, &'a str),
    Relative(Coord, &'a str)
}

fn parse_input<'a>(input: &'a str) -> HashMap<&'a str, Vec<Ins<'a>>> {
    let mut map = HashMap::<&'a str, Vec<Ins<'a>>>::new();

    for line in input.trim().lines() {
        let parts = line.split(" ").collect::<Vec<_>>();

        match parts.as_slice() {
            [lhs, _, "at", coord] => {
                let instruction = Ins::Exact(Coord::from_str(*coord).unwrap());

                map.entry(*lhs).or_default().push(instruction);
            },
            [lhs, _, "between", a, _, b] => {
                let instruction = Ins::Between(*a, *b);

                map.entry(*lhs).or_default().push(instruction);
            },
            [lhs, _, coord, _, rhs] => {
                let instruction = Ins::Relative(Coord::from_str(*coord).unwrap(), *rhs);

                map.entry(*lhs).or_default().push(instruction);
            },
            _ => panic!("Found malformed instruction in input") 
        }
    }

    map
}

fn part_one(input: &str) -> Coord {
    let map = parse_input(input);
    
    let mut knowns = HashMap::<&str, Coord>::new();

    let mut keys = vec!["SHOVEL"];
    let mut stack = vec!["SHOVEL"];

    while !keys.is_empty() {
        for key in keys.drain(0..).collect::<Vec<_>>() {
            for ins in &map[key] {
                match ins {
                    Ins::Between(a, b) => {
                        if !knowns.contains_key(a) { keys.push(*a); }
                        if !knowns.contains_key(b) { keys.push(*b); }

                        stack.push(*a);
                        stack.push(*b);
                    },
                    Ins::Relative(_, a) => {
                        if !knowns.contains_key(a) { keys.push(*a); }
                        stack.push(*a);
                    },
                    Ins::Exact(coord) => {
                        knowns.insert(key, *coord);
                    }
                }
            }   
        }
    }

    while let Some(key) = stack.pop() {
        if knowns.contains_key(key) { continue; }

        for ins in &map[&key] {
            match ins {
                Ins::Exact(_) => continue,
                Ins::Relative(rel, rhs) => {
                    let coord = knowns.get(rhs).unwrap();

                    let new = Coord::new(coord.x + rel.x, coord.y + rel.y);
                    knowns.insert(key, new);
                },
                Ins::Between(a, b) => {
                    let a = knowns.get(a).unwrap();
                    let b = knowns.get(b).unwrap();

                    let new = Coord::new((a.x + b.x) / 2, (a.y + b.y) / 2);
                    knowns.insert(key, new);
                }
            }
        }
    }

    *knowns.get("SHOVEL").unwrap()
}

fn part_two(input: &str) -> Option<Coord> {
    let equations = parse_input_as_equations(input);

    // having to use vectors instead of hashmaps because on my input data this
    // has a 0.3% chance of getting the answer off by one when using hashmaps 😠
    let mut processed_rows: Vec<(&str, Equation)> = Vec::new();

    // this solves all equations, which is fine as at least 80% of the instructions in the 
    // input data are needed to solve for X
    for mut equation in equations {
        for (other_point, other_row_eq) in &processed_rows {
            gaussian_elimination(&mut equation, other_row_eq, other_point);
        }

        if let Some((first_point, first_coef)) = equation
            .coefficients
            .iter()
            .find(|(_, coef)| coef.abs() >= 1e-20)
            .map(|(point, coef)| (*point, *coef))
        {
            for (_, coef) in equation.coefficients.iter_mut() {
                *coef /= first_coef;
            }

            equation.position.x = equation.position.x / first_coef;
            equation.position.y = equation.position.y / first_coef;

            for (_, other_eq) in processed_rows.iter_mut() {
                gaussian_elimination(other_eq, &equation, &first_point);
            }

            processed_rows.push((first_point, equation));
        }
    }

    processed_rows.iter().find(|(name, _)| *name == "X").map(|(_, eq)| eq.position.into())
}

#[derive(Clone, Copy)]
// some of the Between instructions will annoyingly leave us with fractions 
// so we ought to use the finicky floats 
struct Pos {
    x: f64,
    y: f64
}

impl From<Coord> for Pos {
    fn from(value: Coord) -> Self {
        Self { x: value.x as f64, y: value.y as f64 }
    }
}

impl Into<Coord> for Pos {
    fn into(self) -> Coord {
        Coord { x: self.x as i64, y: self.y as i64 }
    }
}

struct Equation<'a> {
    coefficients: Vec<(&'a str, f64)>,
    position: Pos
}

impl<'a> Equation<'a> {
    fn new(a: &'a str, ins: Ins<'a>) -> Equation<'a> {
        match ins {
            Ins::Exact(coords) => Equation {
                // a.x = coords.x; a.y = coords.y
                coefficients: Vec::from([(a, 1.0)]),
                position: Pos::from(coords),
            },
            Ins::Relative(coords, b) => Equation {
                // a.x - b.x = coords.x; a.y - b.y = coords.y
                coefficients: Vec::from([(a, 1.0), (b, -1.0)]),
                position: Pos::from(coords),
            },
            Ins::Between(b, c) => Equation {
                // 2a.x - b.x - c.x = 0; 2a.y - b.y - c.y = 0
                coefficients: Vec::from([
                    (a, 2.0),
                    (b, -1.0),
                    (c, -1.0),
                ]),
                position: Pos { x: 0.0, y: 0.0 },
            },
        }
    }
}

fn parse_input_as_equations<'a>(input: &'a str) -> Vec<Equation<'a>> {
    let mut equations = Vec::new();

    for line in input.trim().lines() {
        let parts = line.split(" ").collect::<Vec<_>>();

        match parts.as_slice() {
            [lhs, _, "at", coord] => {
                let instruction = Ins::Exact(Coord::from_str(*coord).unwrap());

                equations.push(Equation::new(*lhs, instruction));
            },
            [lhs, _, "between", a, _, b] => {
                let instruction = Ins::Between(*a, *b);

                equations.push(Equation::new(*lhs, instruction));
            },
            [lhs, _, coord, _, rhs] => {
                let instruction = Ins::Relative(Coord::from_str(*coord).unwrap(), *rhs);

                equations.push(Equation::new(*lhs, instruction));
            },
            _ => panic!("Found malformed instruction in input")
        }
    }

    equations
}

// I have no idea what this is
fn gaussian_elimination<'a>(a: &mut Equation<'a>, b: &Equation<'a>, point: &'a str) {
    if let Some((_, coef)) = a.coefficients.iter().find(|(p, _)| *p == point).copied() && coef.abs() >= 1e-20 {
        for (node, value) in &b.coefficients {
            if let Some((_, c)) = a.coefficients.iter_mut().find(|(p, _)| p == node) {
                *c -= value * coef;
            } else {
                a.coefficients.push((*node, 0.0 - value * coef));
            }
        }

        a.position.x = a.position.x - b.position.x * coef;
        a.position.y = a.position.y - b.position.y * coef;

        a.coefficients.retain(|(_, v)| v.abs() >= 1e-20);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let expected = Coord { x: 10_976, y: 14_391 };
        let actual = part_one(Seventh::input());
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_two() {
        let expected = Some(Coord { x: 14_912, y: 13_324 });
        let actual = part_two(Seventh::input());
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_one_examples() {
        assert_eq!(Coord { x: 10_185, y: 13_797 }, part_one(Seventh::example_input()));
    }

    #[test]
    fn test_part_two_examples() {
        assert_eq!(None, part_two(Seventh::example_input()));
    }
}
