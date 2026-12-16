use std::{fmt::Display, str::FromStr};

pub trait Solution {
    fn title() -> &'static str;
    fn input() -> &'static str;
    fn example_input() -> &'static str;
    fn part_one(input: &str) -> String;
    fn part_two(input: &str) -> String;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Coord {
    pub x: i64,
    pub y: i64
}

impl Coord {
    pub fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    #[inline(always)]
    pub fn dx(self, x: i64) -> Self {
        Self { x: self.x + x, y: self.y } 
    }

    #[inline(always)]
    pub fn dy(self, y: i64) -> Self {
        Self { x: self.x, y: self.y + y }
    }

    pub fn go(self, dir: Dir) -> Self {
        match dir {
            Dir::Left => self.dx(-1),
            Dir::Right => self.dx(1),
            Dir::Up => self.dy(-1),
            Dir::Down => self.dy(1)
        }
    }

    #[inline]
    /// 90° rightward rotation of a coordinate around the center of a grid with an origin of (0, 0)
    pub fn ror(&mut self, center: Coord) {
        let dx = self.x - center.x;
        let dy = self.y - center.y;
        (self.x, self.y) = (center.x - dy, center.y + dx);
    }

    #[inline]
    /// 90° leftward rotation of a coordinate around the center of a grid with an origin of (0, 0)
    pub fn rol(&mut self, center: Coord) {
        let dx = self.x - center.x;
        let dy = self.y - center.y;
        (self.x, self.y) = (center.x + dy, center.y - dx);
    }

    #[inline]
    /// Horizontal flip of a coordinate in a grid with an origin of (0, 0)
    pub fn flx(&mut self, dimensions: Coord) {
        self.x = dimensions.x - self.x;
    }

    #[inline]
    /// Vertical flip of a coordinate in a grid with an origin of (0, 0)
    pub fn fly(&mut self, dimensions: Coord) {
        self.y = dimensions.y - self.y;
    }

    #[inline]
    pub fn as_index_unchecked(self, dimensions: Coord) -> usize {
        (self.y * dimensions.x + self.x) as usize
    } 

    pub fn iter(dimensions: Coord) -> impl Iterator<Item = Coord> {
        (0..dimensions.y).flat_map(move |y| (0..dimensions.x).map(move |x| Coord::new(x, y)))
    }
}

impl FromStr for Coord {
    type Err = i8;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (lhs, rhs) = s.split_once(",").ok_or(1)?;
        let x = lhs.parse::<i64>().map_err(|_| 2)?;
        let y = rhs.parse::<i64>().map_err(|_| 3)?;

        Ok(Self::new(x, y))
    }
}

impl Display for Coord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Dir {
    Left, Right, Up, Down
}

impl Dir {
    pub const ALL: [Self; 4] = [Self::Left, Self::Right, Self::Up, Self::Down];

    pub fn invert(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            Self::Up => Self::Down,
            Self::Down => Self::Up
        }
    }
}

#[derive(Clone, Debug)]
pub struct Grid<T> {
    pub inner: Vec<T>,
    pub dimensions: Coord
}

impl<T> Grid<T> {
    #[inline]
    pub fn in_bounds(&self, coords: Coord) -> bool {
        0 <= coords.x && coords.x < self.dimensions.x && 0 <= coords.y && coords.y < self.dimensions.y
    }

    #[inline]
    pub fn get_unchecked(&self, coords: Coord) -> &T {
        unsafe { self.inner.get_unchecked(coords.as_index_unchecked(self.dimensions)) }
    }

    #[inline]
    pub fn set_unchecked(&mut self, coords: Coord, item: T) {
        unsafe { *self.inner.get_unchecked_mut(coords.as_index_unchecked(self.dimensions)) = item }
    }

    #[inline]
    pub fn get(&self, coords: Coord) -> Option<&T> {
        self.in_bounds(coords).then(|| self.get_unchecked(coords))
    }

    #[inline]
    pub fn set(&mut self, coords: Coord, item: T) {
        assert!(self.in_bounds(coords));
        self.set_unchecked(coords, item);
    }

    #[inline]
    pub fn get_dir(&self, coords: Coord, dir: Dir) -> Option<&T> {
        self.get(coords.go(dir))
    }

    #[inline]
    pub fn left(&self, coords: Coord) -> Option<&T> {
        self.get_dir(coords, Dir::Left)
    }

    #[inline]
    pub fn right(&self, coords: Coord) -> Option<&T> {
        self.get_dir(coords, Dir::Right)
    }

    #[inline]
    pub fn up(&self, coords: Coord) -> Option<&T> {
        self.get_dir(coords, Dir::Up)
    }

    #[inline]
    pub fn down(&self, coords: Coord) -> Option<&T> {
        self.get_dir(coords, Dir::Down)
    }
}

#[repr(i8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Color {
    R = 0, O = 1, Y = 2, G = 3, B = 4, V = 5, Illegible = -1
}

impl From<char> for Color {
    fn from(value: char) -> Self {
        match value {
            'r' => Self::R, 'o' => Self::O, 'y' => Self::Y,
            'g' => Self::G, 'b' => Self::B, 'v' => Self::V,
            '?' => Self::Illegible,
            _ => panic!("Invalid color")
        }
    }
}

