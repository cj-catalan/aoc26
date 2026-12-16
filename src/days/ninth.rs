use std::{collections::HashMap, fmt::Display};

use aoc26::{Coord, Dir, Grid, Solution};

pub struct Ninth;

impl Solution for Ninth {
    fn title() -> &'static str {
        "Day Nine: Peaceful Parlor"
    }

    fn input() -> &'static str {
        include_str!("../../input/actual/09")
    }

    fn example_input() -> &'static str {
        include_str!("../../input/example/09")
    }

    fn part_one(input: &str) -> String {
        part_one(input).to_string()
    }

    fn part_two(input: &str) -> String {
        part_two(input).to_string()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Sym {
    F, Seven, L, J, Pipe, Dash, Dot, Hash
}

impl Sym {
    fn micros(self) -> usize {
        match self {
            Sym::F => 5, Sym::Seven => 7, Sym::L => 11, Sym::J => 13,
            Sym::Pipe => 2, Sym::Dash => 3, Sym::Dot | Sym::Hash => 0
        }
    }

    fn connectable(self, dir: Dir) -> bool {
        self.dirs().contains(&dir)
    }

    fn dirs(self) -> &'static [Dir] {
        use Dir::*;
        use Sym::*;
        
        match self {
            F => &[Right, Down], L => &[Right, Up], Seven => &[Left, Down], J => &[Left, Up],
            Pipe => &[Up, Down], Dash => &[Left, Right], _ => &[]
        }
    }
}

impl From<char> for Sym {
    fn from(value: char) -> Self {
        match value {
            'F' => Self::F, '7' => Self::Seven, 'L' => Self::L, 'J' => Self::J,
            '|' => Self::Pipe, '-' => Self::Dash, '.' => Self::Dot, '#' => Self::Hash,
            _ => panic!()
        }
    }
}

impl Display for Sym {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Sym::F => write!(f, "┌"), Sym::Seven => write!(f, "┐"), Sym::L => write!(f, "└"), Sym::J => write!(f, "┘"),
            Sym::Pipe => write!(f, "│"), Sym::Dash => write!(f, "─"), Sym::Dot => write!(f, "."), Sym::Hash => write!(f, "#"),
        }
    }
}

trait GridExt {
    fn parse(input: &str) -> Self;
    fn score(&self) -> usize;
    fn get_dir_checked(&self, coords: Coord, dir: Dir) -> Sym;
    fn left_checked(&self, coords: Coord) -> Sym;
    fn right_checked(&self, coords: Coord) -> Sym;
    fn up_checked(&self, coords: Coord) -> Sym;
    fn down_checked(&self, coords: Coord) -> Sym;
}

impl GridExt for Grid<Sym> {
    fn parse(input: &str) -> Self {
        let mut v = Vec::new();

        let mut height = 0;

        for line in input.trim().lines() {
            height += 1;

            v.extend(line.chars().map(<Sym as From<char>>::from));
        }

        let length = v.len() / height;

        Self { inner: v, dimensions: Coord::new(length as i64, height as i64) }
    }

    fn score(&self) -> usize {
        self.inner.iter()
            .enumerate()
            .map(|(i, sym)| (i % self.dimensions.x as usize, i / self.dimensions.y as usize, sym))
            .fold(0, |a, (x, y, sym)| a + sym.micros() * (1 + y + x * 1000))
    }

    #[inline]
    fn get_dir_checked(&self, coords: Coord, dir: Dir) -> Sym {
        self.get_dir(coords, dir).copied().unwrap_or(Sym::Hash)
    }

    #[inline]
    fn left_checked(&self, coords: Coord) -> Sym {
        self.get_dir_checked(coords, Dir::Left)
    }

    #[inline]
    fn right_checked(&self, coords: Coord) -> Sym {
        self.get_dir_checked(coords, Dir::Right)
    }

    #[inline]
    fn up_checked(&self, coords: Coord) -> Sym {
        self.get_dir_checked(coords, Dir::Up)
    }

    #[inline]
    fn down_checked(&self, coords: Coord) -> Sym {
        self.get_dir_checked(coords, Dir::Down)
    }
}

fn part_one(input: &str) -> usize {
    let mut grid = Grid::parse(input);

    let mut finished = false;

    while !finished {
        finished = true;

        for coords in Coord::iter(grid.dimensions) {
            if *grid.get_unchecked(coords) != Sym::Dot {
                continue;
            }
            
            let (left, up, right, down) = (
                grid.left_checked(coords), 
                grid.up_checked(coords), 
                grid.right_checked(coords), 
                grid.down_checked(coords)
            );

            if let Some(sym) = forced_symbol(left, up, right, down) {
                grid.set_unchecked(coords, sym);
                finished = false;
            }
        }
    }
    
    grid.score()
}

fn forced_symbol(left: Sym, up: Sym, right: Sym, down: Sym) -> Option<Sym> {
    use Sym::*;

    let (left_block, left_con, left_free) = (left == Hash, left.connectable(Dir::Right), left == Dot);
    let (right_block, right_con, right_free) = (right == Hash, right.connectable(Dir::Left), right == Dot);
    let (up_block, up_con, up_free) = (up == Hash, up.connectable(Dir::Down), up == Dot);
    let (down_block, down_con, down_free) = (down == Hash, down.connectable(Dir::Up), down == Dot);

    // there has got to be a better way
    if (!left_con && down_con && right_con && !up_con)
    || ((right_con || right_free)
    && (down_con || down_free)
    && (left_block || (!left_free && !left_con))
    && (up_block || (!up_free && !up_con))) {
        Some(F)
    }

    else if (left_con && down_con && !right_con && !up_con) 
    || ((left_con || left_free)
    && (down_con || down_free)
    && (right_block || (!right_free && !right_con))
    && (up_block || (!up_free && !up_con))) {
        Some(Seven)
    }

    else if (!left_con && down_con && !right_con && up_con)
    || ((up_con || up_free)
    && (down_con || down_free)
    && (left_block || (!left_free && !left_con))
    && (right_block || (!right_free && !right_con))) {
        Some(Pipe)
    }

    else if (left_con && !down_con && right_con && !up_con)
    || ((left_con || left_free)
    && (right_con || right_free)
    && (down_block || (!down_free && !down_con))
    && (up_block || (!up_free && !up_con))) {
        Some(Dash)
    }

    else if (!left_con && !down_con && right_con && up_con)
    || ((up_con || up_free)
    && (right_con || right_free)
    && (down_block || (!down_free && !down_con))
    && (left_block || (!left_free && !left_con))) {
        Some(L)
    }

    else if (left_con && !down_con && !right_con && up_con)
    || (((up_con || up_free) || down_block) 
    && ((left_con || left_free) || right_block)
    && (down_block || (!down_free && !down_con))
    && (right_block || (!right_free && !right_con))) {
        Some(J)
    }

    else {
        None
    }
}

fn part_two(input: &str) -> usize {
    let mut grid = Grid::parse(input);
    let mut dsu = Dsu::init(&grid);

    let mut finished = false;

    while !finished {
        finished = true;

        for coords in Coord::iter(grid.dimensions) {
            if *grid.get_unchecked(coords) != Sym::Dot { continue; }

            let (left, up, right, down) = (
                grid.left_checked(coords), 
                grid.up_checked(coords), 
                grid.right_checked(coords), 
                grid.down_checked(coords)
            );

            if let Some(sym) = deduce_symbol(&dsu, coords, left, up, right, down) {
                finished = false;
                grid.set_unchecked(coords, sym);
                for dir in sym.dirs().iter().copied() {
                    dsu.join(coords, coords.go(dir));
                }        
            }
        }
    }

    grid.score()
}

fn deduce_symbol(dsu: &Dsu, coord: Coord, left: Sym, up: Sym, right: Sym, down: Sym) -> Option<Sym> {
    if let Some(sym) = forced_symbol(left, up, right, down) {
        return Some(sym);
    }
    
    use Sym::*;

    let (left_con, up_con, right_con, down_con) = (
        left.connectable(Dir::Right),
        up.connectable(Dir::Down),
        right.connectable(Dir::Left),
        down.connectable(Dir::Up),
    );

    let (left_free, up_free, right_free, down_free) = (
        left_con || left == Dot,
        up_con || up == Dot,
        right_con || right == Dot,
        down_con || down == Dot
    );

    let (left_block, up_block, right_block, down_block) = (
        !left_free || (!left_con && dsu.in_same_group(coord, coord.go(Dir::Left))),
        !up_free || (!up_con && dsu.in_same_group(coord, coord.go(Dir::Up))),
        !right_free || (!right_con && dsu.in_same_group(coord, coord.go(Dir::Right))),
        !down_free || (!down_con && dsu.in_same_group(coord, coord.go(Dir::Down)))
    );

    let free_count = |bools: &[bool]| bools.iter().filter(|c| **c).count();

    if left_block && right_block && free_count(&[up_con, up_free, down_con, down_free]) >= 2 { return Some(Pipe) }
    else if up_block && down_block && free_count(&[left_con, left_free, right_con, right_free]) >= 2 { return Some(Dash) }
    else if up_block && left_block && free_count(&[right_con, right_free, down_con, down_free]) >= 2 { return Some(F) }
    else if up_block && right_block && free_count(&[left_con, left_free, down_con, down_free]) >= 2 { return Some(Seven) }
    else if left_block && down_block && free_count(&[right_con, right_free, up_con, up_free]) >= 2 { return Some(L) }
    else if right_block && down_block && free_count(&[left_con, left_free, up_con, up_free]) >= 2 { return Some(J) }
    else { None }
}

#[derive(Default)]
struct Dsu {
    inner: HashMap<Coord, Coord>
}

impl Dsu {
    fn init(grid: &Grid<Sym>) -> Self {
        let mut dsu = Dsu::default();

        for coords in Coord::iter(grid.dimensions) {
            dsu.insert(coords);
        }

        for coords in Coord::iter(grid.dimensions) {
            let sym = grid.get_unchecked(coords);

            for dir in sym.dirs().iter().copied() {
                dsu.join(coords, coords.go(dir));
            }
        }

        dsu
    }

    fn root(&self, coord: Coord) -> Option<Coord> {
        let mut curr = coord;

        loop {
            let root = self.inner.get(&curr).copied()?;

            if root == curr {
                return Some(curr);
            }

            curr = root;
        }
    }

    fn insert(&mut self, coord: Coord) {
        self.inner.entry(coord).or_insert(coord);
    }

    fn join(&mut self, lhs: Coord, rhs: Coord) {
        if let Some(lhs) = self.root(lhs) && let Some(rhs) = self.root(rhs) && lhs != rhs {
            self.inner.insert(lhs, rhs);
        }
    }

    fn in_same_group(&self, lhs: Coord, rhs: Coord) -> bool {
        match (self.root(lhs), self.root(rhs)) {
            (Some(lhs),  Some(rhs)) => lhs == rhs,
            _ => false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let expected = 8_039_704_492;
        let actual = part_one(Ninth::input());
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_two() {
        let expected = 8_713_616_219;
        let actual = part_two(Ninth::input());
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_one_examples() {
        assert_eq!(290_521, part_one(Ninth::example_input()));
        assert_eq!(50_104, part_one("F-7\n|#|\nL-J"));
        assert_eq!(1_853_455, part_one("..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n.........."));
    }

    #[test]
    fn test_part_two_examples() {
        assert_eq!(662_985, part_two(Ninth::example_input()));
        assert_eq!(50_104, part_two("F-7\n|#|\nL-J"));
        assert_eq!(2_663_193, part_two("..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n.........."));
    }
}
