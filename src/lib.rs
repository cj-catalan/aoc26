pub trait Solution {
    fn title() -> &'static str;
    fn input() -> &'static str;
    fn example_input() -> &'static str;
    fn part_one(input: &str) -> String;
    fn part_two(input: &str) -> String;
}
