use aoc26::Solution;
use crate::days::*;

mod box_drawing {
    pub const HORIZONTAL: char = '─';
    pub const VERTICAL: char = '│';
    pub const DOWN_RIGHT: char = '┌';
    pub const DOWN_LEFT: char = '┐';
    pub const UP_RIGHT: char = '└';
    pub const UP_LEFT: char = '┘';
}

fn boxed_print<Day: Solution>() {
    use box_drawing::{ 
        HORIZONTAL as H,
        VERTICAL as V,
        DOWN_RIGHT as A,
        DOWN_LEFT as B,
        UP_RIGHT as C,
        UP_LEFT as D
    };

    let part_one = Day::part_one(Day::input());
    let part_two = Day::part_two(Day::input());
    let part_one_example = Day::part_one(Day::example_input());
    let part_two_example = Day::part_two(Day::example_input());

    let max_output = part_one.len().max(part_two.len()).max(part_one_example.len()).max(part_two_example.len());
    let top_base_len = Day::title().len() + 8;
    let output_base_len = 24 + max_output;
    let max_offset = output_base_len.max(top_base_len);
    let extension = max_offset - top_base_len;
    let o = max_offset - 24;

    println!("{A}{H}{H} {} {}{H}{H}{B}", Day::title(), std::iter::repeat(H).take(extension).collect::<String>());
    println!("{V}  Part One          {:<o$}  {V}", part_one);
    println!("{V}  Part Two          {:<o$}  {V}", part_two);
    println!("{V}  Part One Example  {:<o$}  {V}", part_one_example);
    println!("{V}  Part Two Example  {:<o$}  {V}", part_two_example);
    println!("{C}{H}{H}{H}{}{H}{H}{H}{D}", std::iter::repeat(H).take(Day::title().len() + extension).collect::<String>());
    println!();
}

pub fn print_all() {
    boxed_print::<First>();
    boxed_print::<Second>();
    boxed_print::<Third>();
    boxed_print::<Fourth>();
    boxed_print::<Fifth>();
    boxed_print::<Sixth>();
    boxed_print::<Seventh>();
    boxed_print::<Eighth>();
    boxed_print::<Ninth>();
    boxed_print::<Tenth>();
    boxed_print::<Eleventh>();
    boxed_print::<Twelfth>();
}

pub fn print_answers(idents: &[String]) {
    for ident in idents {
        match ident.to_ascii_lowercase().as_str() {
            "1" | "01" | "one" | "first" => boxed_print::<First>(),
            "2" | "02" | "two" | "second" => boxed_print::<Second>(),
            "3" | "03" | "three" | "third" => boxed_print::<Third>(),
            "4" | "04" | "four" | "fourth" => boxed_print::<Fourth>(),
            "5" | "05" | "five" | "fifth" => boxed_print::<Fifth>(),
            "6" | "06" | "six" | "sixth" => boxed_print::<Sixth>(),
            "7" | "07" | "seven" | "seventh" => boxed_print::<Seventh>(),
            "8" | "08" | "eight" | "eighth" => boxed_print::<Eighth>(),
            "9" | "09" | "nine" | "ninth" => boxed_print::<Ninth>(),
            "10" | "ten" | "tenth" => boxed_print::<Tenth>(),
            "11" | "eleven" | "eleventh" => boxed_print::<Eleventh>(),
            "12" | "twelve" | "twelfth" => boxed_print::<Twelfth>(),
            _ => eprintln!("Unrecognised identifier `{ident}`")
        }
    }
}
