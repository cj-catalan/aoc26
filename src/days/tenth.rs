use std::{cmp::Reverse, collections::{BinaryHeap, HashMap, VecDeque}, fmt::Display};

use aoc26::{Coord, Dir, Grid, Solution};

pub struct Tenth;

impl Solution for Tenth {
    fn title() -> &'static str {
        "Day Ten: Icy Expanse"
    }
    
    fn input() -> &'static str {
        include_str!("../../input/actual/10")
    }

    fn example_input() -> &'static str {
        include_str!("../../input/example/10")
    }

    fn part_one(input: &str) -> String {
        part_one(input).to_string()
    }

    fn part_two(input: &str) -> String {
        part_two(input).to_string()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Cell {
    Robot, Shelter, Path, Wall
}

impl From<char> for Cell {
    fn from(value: char) -> Self {
        match value {
            '@' => Self::Robot, 'S' => Self::Shelter, '.' => Self::Path, '#' => Self::Wall, _ => panic!()
        }
    }
}

impl Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Robot => write!(f, "@"), Self::Shelter => write!(f, "S"), Self::Path => write!(f, "."), Self::Wall => write!(f, "#")
        }
    }
}

impl GridExt for Grid<Cell> {
    fn cells(&self, cell: Cell) -> impl Iterator<Item = Coord> {
        Coord::iter(self.dimensions)
            .zip(self.inner.iter())
            .filter_map(move |(coord, &c)| (c == cell).then_some(coord))
    }

    fn robots(&self) -> impl Iterator<Item = Coord> { 
        self.cells(Cell::Robot) 
    }

    fn shelters(&self) -> impl Iterator<Item = Coord> { 
        self.cells(Cell::Shelter) 
    }
}

trait GridExt {
    fn cells(&self, cell: Cell) -> impl Iterator<Item = Coord>;
    fn robots(&self) -> impl Iterator<Item = Coord>;
    fn shelters(&self) -> impl Iterator<Item = Coord>;
}

fn parse_input(input: &str) -> Vec<(Grid<Cell>, HashMap<Coord, Vec<Dir>>, HashMap<Coord, usize>)> {
    let mut output = Vec::new();

    let mut grids = Vec::new();
    let mut cell_buf = Vec::new();
    let mut height = 0;

    for line in input.trim().lines().chain("\n".lines()) {
        if line.is_empty() {
            let length = cell_buf.len() / height;

            grids.push(Grid { inner: cell_buf.drain(0..).collect(), dimensions: Coord::new(length as i64, height as i64) });
            height = 0;
            continue;
        }

        cell_buf.extend(line.chars().map(<Cell as From<char>>::from));
        height += 1;
    }

    for grid in grids {
        let mut dirs = HashMap::new();

        for coords in Coord::iter(grid.dimensions) {
            if let Some(cell) = grid.get(coords).copied() && cell != Cell::Wall {
                let mut dir_buf = Vec::new();

                for dir in Dir::ALL {
                    if let Some(cell) = grid.get_dir(coords, dir).copied() && cell != Cell::Wall {
                        dir_buf.push(dir);
                    }
                }

                if !dir_buf.is_empty() {
                    dirs.insert(coords, dir_buf);
                }
            }
        }

        let mut distances = HashMap::<Coord, usize>::new();

        for shelter in grid.shelters() {
            distances.insert(shelter, 0);

            let mut queue = VecDeque::<(Coord, usize)>::new();

            queue.push_back((shelter, 0));

            while let Some((coord, step)) = queue.pop_front() {
                for dir in dirs[&coord].iter().copied() {
                    let new = coord.go(dir);

                    if let Some(cell) = grid.get(new).copied() && cell != Cell::Wall {
                        if !distances.contains_key(&new) {
                            distances.insert(new, step + 1);
                            queue.push_back((new, step + 1));
                        }
                    }
                }
            }
        }

        output.push((grid, dirs, distances));
    }

    output
}

fn part_one(input: &str) -> usize {
    let grids = parse_input(input);

    let mut step_count = Vec::<Vec::<usize>>::new();

    // we precalculate each square's distance to the shelter when we parse the input,
    // so we just need to take the robot's distance and be done, but, I wrote this part
    // before having preprocessed the distances, and, I'm keeping it here
    for (grid, dirs, _dists) in &grids {
        let mut steps_here = Vec::new();

        for robot in grid.robots() {
            struct StackEnt {
                coords: Coord,
                origin: Option<Dir>,
                steps: usize
            }

            let mut stack = Vec::<StackEnt>::new();

            stack.push(StackEnt { coords: robot, origin: None, steps: 0 });

            while let Some(e) = stack.pop() {
                let (coords, origin, steps) = (e.coords, e.origin, e.steps);

                if grid.get(coords).copied() == Some(Cell::Shelter) {
                    steps_here.push(steps);
                    break;
                }

                let dirs = dirs[&coords].iter()
                    .filter(|dir| origin.is_none_or(|orig| **dir != orig))
                    .copied()
                    .collect::<Vec<_>>();

                if dirs.len() == 0 {
                    // dead end
                    continue;
                }

                for dir in dirs {
                    stack.push(StackEnt { coords: coords.go(dir), origin: Some(dir.invert()), steps: steps + 1 });
                }
            }
        }

        step_count.push(steps_here);
    }

    step_count.into_iter()
        .map(|steps| steps.iter().sum::<usize>())
        .fold(1, |a, x| a * x)
}

fn part_two(input: &str) -> usize {
    let grids = parse_input(input);

    let mut total = 1;

    for (grid, _dirs, dists) in grids {
        let max = grid.robots().flat_map(|c| dists.get(&c)).copied().max().unwrap();

        let mut seen = HashMap::<Vec<Coord>, usize>::from([(grid.robots().collect(), 0)]);
        // min heap
        let mut queue = BinaryHeap::<(Reverse<(usize, usize)>, Vec<Coord>)>::from([(Reverse((max, 0)), grid.robots().collect())]);
        
        while let Some((Reverse((max, step)), nodes)) = queue.pop() {
            if max == step {
                total *= step;
                break;
            }

            if seen[&nodes] < step {
                continue;
            }

            for dir in Dir::ALL {
                let next = nodes.iter().map(|c| {
                    let new = c.go(dir);
                    if let Some(cell) = grid.get(new).copied() && cell != Cell::Wall {
                        new
                    } else {
                        *c
                    }
                }).collect::<Vec<_>>();

                if seen.get(&next).is_none_or(|s| *s > step + 1) {
                    let max = next.iter().flat_map(|c| dists.get(c)).copied().max().unwrap();
                    seen.insert(next.clone(), step + 1);
                    queue.push((Reverse((step + 1 + max, step + 1)), next));
                }
            }
        }
    }

    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let expected = 40_356_020_224;
        let actual = part_one(Tenth::input());
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_two() {
        let expected = 775_617_024;
        let actual = part_two(Tenth::input());
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_one_examples() {
        assert_eq!(48_384, part_one(Tenth::example_input()));
    }

    #[test]
    fn test_part_two_examples() {
        assert_eq!(21 * 16 * 34, part_two(Tenth::example_input()));
    }
}
