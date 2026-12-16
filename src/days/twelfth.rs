use std::{collections::{HashMap, HashSet, VecDeque}, fmt::Display};

use aoc26::{Coord, Dir, Grid, Solution};

pub struct Twelfth;

impl Solution for Twelfth {
    fn title() -> &'static str {
        "Day Twelve: Unfathomable Workshop"
    }

    fn input() -> &'static str {
        include_str!("../../input/actual/12")
    }

    fn example_input() -> &'static str {
        include_str!("../../input/example/12")
    }

    fn part_one(input: &str) -> String {
        part_one(input).to_string()
    }

    fn part_two(_input: &str) -> String {
        part_two().to_string()
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq)]
enum Cell { 
    Path, Wall 
}

impl From<char> for Cell { 
    fn from(value: char) -> Self { 
        match value { 
            '.' => Self::Path, '#' => Self::Wall, 
            _ => panic!() 
        } 
    } 
}

impl Display for Cell { 
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { 
        match self { 
            Self::Path => write!(f, "."), Self::Wall => write!(f, "#") 
        } 
    } 
}

#[derive(Debug)]
struct Room {
    tag: char,
    schematic: Grid<char>,
    costs: HashMap<(Dir, Dir), usize>
}

fn parse_input(input: &str) -> HashMap<char, Room> {
    let mut rooms = HashMap::new();
    let mut lines = input.lines();
    
    while let Some(line) = lines.next() {
        if line.get(0..4) == Some("Room") {
            let tag = line.split("\"").nth(1).unwrap().chars().next().unwrap();

            let _blank = lines.next();

            let mut schematic = Vec::new();
            let mut height = 0;

            while let Some(line) = lines.next() {
                if line.is_empty() { break; }
                schematic.extend(line.chars());
                height += 1;
            }

            let length = schematic.len() / height;
            let dimensions = Coord::new(length as i64, height as i64);

            let mut maze = Vec::<Cell>::new();

            while let Some(line) = lines.next() {
                if line.is_empty() { break; }
                maze.extend(line.chars().map(<Cell as From<char>>::from));
            }

            let schematic = Grid { inner: schematic, dimensions };
            let maze = Grid { inner: maze, dimensions };

            let mut dirs: HashMap<Coord, Vec<Dir>> = HashMap::new();
            let mut exits: HashMap<Dir, Coord> = HashMap::new();
            let mut costs: HashMap<(Dir, Dir), usize> = HashMap::new();

            for coords in Coord::iter(dimensions) {
                if *maze.get_unchecked(coords) != Cell::Path { continue; }

                for dir in Dir::ALL {
                    let new = coords.go(dir);

                    if !maze.in_bounds(new) {
                        continue;
                    }

                    if *maze.get_unchecked(new) == Cell::Path {
                        dirs.entry(coords).or_default().push(dir);
                    }
                }

                if coords.x == 0 { exits.insert(Dir::Left, coords); }
                if coords.x == length as i64 - 1 { exits.insert(Dir::Right, coords); }
                if coords.y == 0 { exits.insert(Dir::Up, coords); }
                if coords.y == height as i64 - 1 { exits.insert(Dir::Down, coords); }
            }

            let possible_exits = [Dir::Right, Dir::Up, Dir::Down];
            let possible_entrances = [Dir::Left, Dir::Up, Dir::Down];
            
            for to in possible_exits {
                let exit = exits[&to];

                let mut visited = HashSet::<Coord>::from([exit]);
                let mut queue = VecDeque::<(Coord, usize)>::from([(exit, 0)]);

                while let Some((coord, step)) = queue.pop_front() {
                    for from in possible_entrances {
                        if to == from { continue; }

                        if exits[&from] == coord {
                            costs.insert((from, to), step);
                            break;
                        }
                    }
                    
                    if let Some(dirs) = dirs.get(&coord) {
                        for dir in dirs.iter().copied() {
                            let new = coord.go(dir);

                            if visited.insert(new) {
                                queue.push_back((new, step + 1));
                            }
                        }
                    }
                }
            }

            let room = Room { tag, schematic, costs };

            rooms.insert(tag, room);
        }
    }

    rooms
}

fn part_one(input: &str) -> usize {
    let mut curr = parse_input(input);
    let mut next = HashMap::new();

    for _ in 0..9 {
        next.clear();

        next.extend(curr.iter().map(|(&tag, room)| (tag, room.recurse(&curr))));

        (curr, next) = (next, curr);
    }

    curr[&'T'].costs[&(Dir::Left, Dir::Right)]
}

impl Room {
    fn get_schematic(&self, coords: Coord) -> Option<char> {
        self.schematic.in_bounds(coords).then(|| *self.schematic.get_unchecked(coords))
    }
    
    fn rec_distances(
        &self,
        starts: impl IntoIterator<Item = ((Coord, Dir), usize)>,
        others: &HashMap<char, Self>
    ) -> HashMap<(Coord, Dir), usize> {
        let mut distances = HashMap::new();
        let mut queue = VecDeque::from_iter(starts);

        while let Some(((pos, side), cost)) = queue.pop_front() {
            let Some(r) = self.get_schematic(pos).and_then(|id| others.get(&id)) else {
                continue;
            };

            if distances.get(&(pos, side)).copied().is_some_and(|old| old < cost) {
                continue;
            }

            distances.insert((pos, side), cost);

            let (external, internal) = match side {
                Dir::Up => (
                    (pos.go(Dir::Up), Dir::Down),
                    [
                        (Dir::Left, r.costs.get(&(Dir::Left, Dir::Up))),
                        (Dir::Down, r.costs.get(&(Dir::Up, Dir::Down))),
                        (Dir::Right, r.costs.get(&(Dir::Up, Dir::Right))),
                    ],
                ),
                Dir::Right => (
                    (pos.go(Dir::Right), Dir::Left),
                    [
                        (Dir::Up, r.costs.get(&(Dir::Up, Dir::Right))),
                        (Dir::Left, r.costs.get(&(Dir::Left, Dir::Right))),
                        (Dir::Down, r.costs.get(&(Dir::Down, Dir::Right))),
                    ],
                ),
                Dir::Down => (
                    (pos.go(Dir::Down), Dir::Up),
                    [
                        (Dir::Left, r.costs.get(&(Dir::Left, Dir::Down))),
                        (Dir::Up, r.costs.get(&(Dir::Up, Dir::Down))),
                        (Dir::Right, r.costs.get(&(Dir::Down, Dir::Right))),
                    ],
                ),
                Dir::Left => (
                    (pos.go(Dir::Left), Dir::Right),
                    [
                        (Dir::Up, r.costs.get(&(Dir::Left, Dir::Up))),
                        (Dir::Right, r.costs.get(&(Dir::Left, Dir::Right))),
                        (Dir::Down, r.costs.get(&(Dir::Left, Dir::Down))),
                    ],
                ),
            };

            queue.push_back((external, cost + 1));

            queue.extend(internal
                .into_iter()
                .filter_map(|(s, c)| Some(((pos, s), c? + cost))));

        }
        
        distances
    }

    fn recurse(&self, others: &HashMap<char, Self>) -> Self {
        let w = self.schematic.dimensions.x;
        let h = self.schematic.dimensions.y;

        let costs_from_top = self.rec_distances(
            (0..w).map(|x| ((Coord::new(x, 0), Dir::Up), 0)), 
            others
        );

        let costs_from_right = self.rec_distances(
            (0..h).map(|y| ((Coord::new(w - 1, y), Dir::Right), 0)),
            others,
        );

        let costs_from_bottom = self.rec_distances(
            (0..w).map(|x| ((Coord::new(x, h - 1), Dir::Down), 0)),
            others,
        );

        let mut costs = HashMap::new();

        (0..h)
            .map(|y| (Coord::new(w - 1, y), Dir::Right))
            .filter_map(|k| costs_from_top.get(&k).copied())
            .min()
            .and_then(|cost| costs.insert((Dir::Up, Dir::Right), cost));

        (0..w)
            .map(|x| (Coord::new(x, h - 1), Dir::Down))
            .filter_map(|k| costs_from_top.get(&k).copied())
            .min()
            .and_then(|cost| costs.insert((Dir::Up, Dir::Down), cost));

        (0..h)
            .map(|y| (Coord::new(0, y), Dir::Left))
            .filter_map(|k| costs_from_top.get(&k).copied())
            .min()
            .and_then(|cost| costs.insert((Dir::Left, Dir::Up), cost));

        (0..w)
            .map(|x| (Coord::new(x, h - 1), Dir::Down))
            .filter_map(|k| costs_from_right.get(&k).copied())
            .min()
            .and_then(|cost| costs.insert((Dir::Down, Dir::Right), cost));
        
        (0..h)
            .map(|y| (Coord::new(0, y), Dir::Left))
            .filter_map(|k| costs_from_right.get(&k).copied())
            .min()
            .and_then(|cost| costs.insert((Dir::Left, Dir::Right), cost));

        (0..h)
            .map(|y| (Coord::new(0, y), Dir::Left))
            .filter_map(|k| costs_from_bottom.get(&k).copied())
            .min()
            .and_then(|cost| costs.insert((Dir::Left, Dir::Down), cost));

        Self {
            tag: self.tag,
            schematic: self.schematic.clone(),
            costs
        }
    }
}

fn part_two() -> &'static str { "Happy Holidays!" }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let expected = 990_240_950_358_056;
        let actual = part_one(Twelfth::input());
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_two() {
        assert!(true)
    }

    #[test]
    fn test_part_one_examples() {
        assert_eq!(19_472_200, part_one(Twelfth::example_input()));
    }

    #[test]
    fn test_part_two_examples() {
        assert!(true)
    }
}
