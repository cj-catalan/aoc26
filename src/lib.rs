pub trait Solution {
    fn title() -> &'static str;
    fn input() -> &'static str;
    fn example_input() -> &'static str;
    fn part_one(input: &str) -> String;
    fn part_two(input: &str) -> String;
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

